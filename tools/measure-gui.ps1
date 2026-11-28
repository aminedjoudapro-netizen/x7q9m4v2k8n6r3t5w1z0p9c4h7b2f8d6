#Requires -Version 7.2
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Executable,[ValidateRange(20,120)][int]$Seconds=20)
$ErrorActionPreference='Stop'
$profile=Join-Path ([IO.Path]::GetTempPath()) ('sw-bench-'+[guid]::NewGuid())
$start=[Diagnostics.ProcessStartInfo]::new((Resolve-Path -LiteralPath $Executable).Path)
$start.UseShellExecute=$false
$start.ArgumentList.Add('--validation-profile')
$start.Environment['WEBVIEW2_USER_DATA_FOLDER']=$profile
$app=[Diagnostics.Process]::Start($start)
try {
    Start-Sleep -Seconds 5
    function SampleTree {
        $all=Get-CimInstance Win32_Process -Property ProcessId,ParentProcessId,CreationDate,WorkingSetSize,KernelModeTime,UserModeTime
        $tree=[Collections.Generic.HashSet[uint32]]::new()
        [void]$tree.Add([uint32]$app.Id)
        do {
            $count=$tree.Count
            foreach($item in $all){
                if($tree.Contains([uint32]$item.ParentProcessId) -and $item.CreationDate -ge $app.StartTime.AddSeconds(-1)){
                    [void]$tree.Add([uint32]$item.ProcessId)
                }
            }
        } while($tree.Count -gt $count)
        $sample=@{}
        foreach($item in $all){ if($tree.Contains([uint32]$item.ProcessId)){
            $sample["$($item.ProcessId):$($item.CreationDate.Ticks)"]=@(([double]$item.KernelModeTime+[double]$item.UserModeTime),[double]$item.WorkingSetSize)
        }}
        return $sample
    }
    $a=SampleTree
    $timer=[Diagnostics.Stopwatch]::StartNew()
    Start-Sleep -Seconds $Seconds
    $b=SampleTree
    $timer.Stop()
    if($app.HasExited){throw 'Benchmark process exited early'}
    $cpuTicks=0.0
    $ram=0.0
    foreach($k in $b.Keys){$ram+=$b[$k][1]; if($a.ContainsKey($k)){$cpuTicks+=$b[$k][0]-$a[$k][0]}}
    [pscustomobject]@{elapsed_s=$timer.Elapsed.TotalSeconds; sampled_processes=$b.Count; tree_working_set_mib=[Math]::Round($ram/1MB,2); cpu_pct_machine=[Math]::Round(100*$cpuTicks/1e7/$timer.Elapsed.TotalSeconds/[Environment]::ProcessorCount,3)} | ConvertTo-Json -Compress
} finally {
    if(!$app.HasExited){[void]$app.CloseMainWindow();if(!$app.WaitForExit(5000)){$app.Kill($true)}}
    $app.Dispose()
}
