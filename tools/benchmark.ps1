#Requires -Version 7.2
[CmdletBinding()]
param(
    [string] $Executable = (Join-Path $PSScriptRoot '..\target\release\sw-report.exe'),
    [ValidateRange(1, 1000)] [int] $Runs = 30,
    [ValidateRange(1, 600)] [int] $TimeoutSeconds = 30
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

if (!$IsWindows) {
    [Console]::Error.WriteLine('benchmark: windows_required')
    exit 1
}

try {
    $binary = Get-Item -LiteralPath $Executable
    if ($binary -isnot [IO.FileInfo] -or $binary.Extension -ne '.exe') {
        throw 'invalid executable'
    }
} catch {
    [Console]::Error.WriteLine('benchmark: executable_unavailable')
    exit 1
}

# Le handle conservé après la sortie permet d'obtenir le pic suivi par Windows.
try {
    if (-not ('SystemWorks.Benchmark.ProcessMemory' -as [type])) {
        Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

namespace SystemWorks.Benchmark {
    public static class ProcessMemory {
        [StructLayout(LayoutKind.Sequential)]
        private struct MemoryCounters {
            public uint Size, PageFaultCount;
            public UIntPtr PeakWorkingSetSize, WorkingSetSize;
            public UIntPtr QuotaPeakPagedPoolUsage, QuotaPagedPoolUsage;
            public UIntPtr QuotaPeakNonPagedPoolUsage, QuotaNonPagedPoolUsage;
            public UIntPtr PagefileUsage, PeakPagefileUsage;
        }

        [DllImport("kernel32.dll", ExactSpelling = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool K32GetProcessMemoryInfo(
            IntPtr process, out MemoryCounters counters, uint size);

        public static ulong ReadPeakWorkingSet(IntPtr process) {
            if (!K32GetProcessMemoryInfo(process, out var counters,
                    (uint)Marshal.SizeOf<MemoryCounters>())) {
                throw new InvalidOperationException();
            }
            return counters.PeakWorkingSetSize.ToUInt64();
        }
    }
}
'@
    }
} catch {
    [Console]::Error.WriteLine('benchmark: memory_instrumentation_unavailable')
    exit 1
}

function Assert-Object([System.Text.Json.JsonElement] $Element) {
    if ($Element.ValueKind -ne 'Object') { throw 'expected object' }
}

function Assert-TextFields([System.Text.Json.JsonElement] $Object, [string[]] $Fields) {
    Assert-Object $Object
    foreach ($name in $Fields) {
        $field = $Object.GetProperty($name)
        if ($field.ValueKind -ne 'String' -or [string]::IsNullOrWhiteSpace($field.GetString())) {
            throw 'expected text'
        }
    }
}

function Test-ReportSchema([string] $Text) {
    try {
        $doc = [System.Text.Json.JsonDocument]::Parse($Text)
        try {
            $report = $doc.RootElement
            Assert-TextFields $report @('timestamp')
            $timestamp = $report.GetProperty('timestamp')
            $parsedDate = [DateTimeOffset]::MinValue
            if ($timestamp.GetString() -cnotmatch '^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d{1,9})?(?:Z|\+00:00)$' -or
                !$timestamp.TryGetDateTimeOffset([ref] $parsedDate)) {
                return $false
            }

            $hardware = $report.GetProperty('hardware')
            Assert-Object $hardware
            foreach ($name in @('cpu_name', 'disk_volume', 'gpu_name')) {
                $field = $hardware.GetProperty($name)
                if ($field.ValueKind -ne 'Null' -and ($field.ValueKind -ne 'String' -or
                    [string]::IsNullOrWhiteSpace($field.GetString()))) {
                    return $false
                }
            }

            $integers = @{}
            foreach ($name in @('cpu_clock_mhz', 'logical_processors', 'memory_total_bytes',
                    'memory_used_bytes', 'disk_total_bytes', 'disk_free_bytes', 'battery_percent')) {
                $field = $hardware.GetProperty($name)
                if ($field.ValueKind -eq 'Null') { continue }
                $number = [uint64] 0
                if ($field.ValueKind -ne 'Number' -or !$field.TryGetUInt64([ref] $number)) {
                    return $false
                }
                $integers[$name] = $number
            }
            if (($integers.ContainsKey('battery_percent') -and $integers.battery_percent -gt 100) -or
                ($integers.ContainsKey('memory_used_bytes') -and
                    (!$integers.ContainsKey('memory_total_bytes') -or $integers.memory_used_bytes -gt $integers.memory_total_bytes)) -or
                ($integers.ContainsKey('disk_free_bytes') -and
                    (!$integers.ContainsKey('disk_total_bytes') -or $integers.disk_free_bytes -gt $integers.disk_total_bytes))) {
                return $false
            }

            foreach ($name in @('cpu_percent', 'disk_read_bytes_per_sec', 'disk_write_bytes_per_sec', 'temperature_c')) {
                $field = $hardware.GetProperty($name)
                if ($field.ValueKind -eq 'Null') { continue }
                $number = [double] 0
                if ($field.ValueKind -ne 'Number' -or !$field.TryGetDouble([ref] $number) -or
                    ![double]::IsFinite($number) -or
                    ($name -ne 'temperature_c' -and $number -lt 0) -or
                    ($name -eq 'cpu_percent' -and $number -gt 100)) {
                    return $false
                }
            }

            $battery = $hardware.GetProperty('battery_present').ValueKind.ToString()
            if ($battery -notin @('Null', 'True', 'False') -or
                ($integers.ContainsKey('battery_percent') -and $battery -ne 'True')) {
                return $false
            }
            $diskModels = $hardware.GetProperty('disk_models')
            if ($diskModels.ValueKind -eq 'Array') {
                foreach ($model in $diskModels.EnumerateArray()) {
                    if ($model.ValueKind -ne 'String' -or [string]::IsNullOrWhiteSpace($model.GetString())) {
                        return $false
                    }
                }
            } elseif ($diskModels.ValueKind -ne 'Null') {
                return $false
            }

            $diagnostics = $report.GetProperty('diagnostics')
            Assert-Object $diagnostics
            $checks = $diagnostics.GetProperty('checks')
            $findings = $diagnostics.GetProperty('findings')
            if ($checks.ValueKind -ne 'Array' -or $findings.ValueKind -ne 'Array' -or $checks.GetArrayLength() -eq 0) {
                return $false
            }
            foreach ($check in $checks.EnumerateArray()) {
                Assert-TextFields $check @('id', 'name', 'detail', 'status')
                Assert-TextFields $check.GetProperty('fr') @('name', 'detail')
                if ($check.GetProperty('status').GetString() -cnotin @('ok', 'review', 'unavailable', 'partial')) {
                    return $false
                }
            }
            $localizedFinding = @('title', 'evidence', 'impact', 'recommendation')
            foreach ($finding in $findings.EnumerateArray()) {
                Assert-TextFields $finding ($localizedFinding + @('id', 'severity', 'confidence', 'scope', 'cause'))
                Assert-TextFields $finding.GetProperty('fr') $localizedFinding
                if ($finding.GetProperty('severity').GetString() -cnotin @('critical', 'error', 'warning', 'info') -or
                    $finding.GetProperty('confidence').GetString() -cnotin @('high', 'medium', 'low')) {
                    return $false
                }
            }
            return $true
        } finally {
            $doc.Dispose()
        }
    } catch {
        return $false
    }
}

function Measure-ReportProcess([string] $Path, [int] $TimeoutMs) {
    $startInfo = [Diagnostics.ProcessStartInfo]::new($Path)
    $startInfo.UseShellExecute = $false
    $startInfo.CreateNoWindow = $true
    $startInfo.RedirectStandardOutput = $true
    $startInfo.RedirectStandardError = $true
    $utf8 = [Text.UTF8Encoding]::new($false, $true)
    $startInfo.StandardOutputEncoding = $utf8
    $startInfo.StandardErrorEncoding = $utf8

    $process = [Diagnostics.Process]::new()
    $process.StartInfo = $startInfo
    $started = $false
    $failure = 'process_start_failed'
    try {
        $timer = [Diagnostics.Stopwatch]::StartNew()
        $started = $process.Start()
        if (!$started) { return @{ Failure = $failure } }

        $failure = 'process_capture_failed'
        $handle = $process.Handle
        $outputTask = $process.StandardOutput.ReadToEndAsync()
        $errorTask = $process.StandardError.ReadToEndAsync()
        if (!$process.WaitForExit($TimeoutMs)) { return @{ Failure = 'process_timeout' } }
        $timer.Stop()
        if ($process.ExitCode -ne 0) { return @{ Failure = 'nonzero_exit' } }

        $failure = 'process_metrics_unavailable'
        $cpuMs = $process.TotalProcessorTime.TotalMilliseconds
        $peakBytes = [SystemWorks.Benchmark.ProcessMemory]::ReadPeakWorkingSet($handle)
        if ($peakBytes -eq 0) { return @{ Failure = $failure } }

        $failure = 'process_capture_failed'
        $remaining = [Math]::Max(1, $TimeoutMs - $timer.ElapsedMilliseconds)
        if (![Threading.Tasks.Task]::WaitAll(@($outputTask, $errorTask), [int] $remaining)) {
            return @{ Failure = 'process_timeout' }
        }
        if (![string]::IsNullOrWhiteSpace($errorTask.GetAwaiter().GetResult())) {
            return @{ Failure = 'unexpected_stderr' }
        }
        $report = $outputTask.GetAwaiter().GetResult()
        if (![string]::IsNullOrWhiteSpace($report) -and (Test-ReportSchema $report)) {
            return @{ WallMs = $timer.Elapsed.TotalMilliseconds; CpuMs = $cpuMs; PeakBytes = $peakBytes }
        }
        return @{ Failure = 'invalid_report_schema' }
    } catch {
        return @{ Failure = $failure }
    } finally {
        if ($started) {
            try {
                if (!$process.HasExited) {
                    $process.Kill()
                    $null = $process.WaitForExit(1000)
                }
            } catch [InvalidOperationException] {
                # Le processus peut se terminer entre le contrôle et la demande d'arrêt.
            } catch {
                [Console]::Error.WriteLine('benchmark: subprocess_cleanup_failed')
            }
        }
        $process.Dispose()
    }
}

function Get-PercentileSummary([double[]] $Samples) {
    [Array]::Sort($Samples)
    [ordered] @{
        p50 = [Math]::Round($Samples[[int] [Math]::Ceiling(0.50 * $Samples.Length) - 1], 3)
        p95 = [Math]::Round($Samples[[int] [Math]::Ceiling(0.95 * $Samples.Length) - 1], 3)
        max = [Math]::Round($Samples[-1], 3)
    }
}

$wall = [double[]]::new($Runs)
$cpu = [double[]]::new($Runs)
$workingSet = [double[]]::new($Runs)
for ($index = 0; $index -lt $Runs; $index++) {
    $result = Measure-ReportProcess $binary.FullName ($TimeoutSeconds * 1000)
    if ($result.ContainsKey('Failure')) {
        [Console]::Error.WriteLine("benchmark: $($result.Failure) (run $($index + 1)/$Runs)")
        exit 1
    }
    $wall[$index] = $result.WallMs
    $cpu[$index] = $result.CpuMs
    $workingSet[$index] = $result.PeakBytes / 1MB
}

[ordered] @{
    runs = $Runs
    reports_validated = $Runs
    wall_ms = Get-PercentileSummary $wall
    cpu_ms = Get-PercentileSummary $cpu
    peak_working_set_mib = Get-PercentileSummary $workingSet
} | ConvertTo-Json -Depth 3
