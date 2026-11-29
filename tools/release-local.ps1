#Requires -Version 7.2
[CmdletBinding()]
param()

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if ($env:SYSTEMWORKS_OWNER_PUBLIC_KEY_B64) { throw 'Owner test builds require a separate output directory.' }
if (!$IsWindows) { throw 'Local desktop delivery requires Windows.' }
$project = (Resolve-Path "$PSScriptRoot/..").Path
$desktop = [Environment]::GetFolderPath('DesktopDirectory')
$destination = Join-Path $desktop 'SystemWorks.exe'
$stateDir = Join-Path $project '.artifacts/desktop-delivery'
[IO.Directory]::CreateDirectory($stateDir) | Out-Null
$lock = [IO.File]::Open((Join-Path $stateDir 'publish.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
Push-Location $project
try {
    if (!(Get-Command rc.exe -ErrorAction SilentlyContinue)) {
        $sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\rc.exe" |
            Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
        if (!$sdk) { throw 'Windows SDK x64 rc.exe is required.' }
        $env:Path = "$($sdk.DirectoryName);$env:Path"
    }
    if (!$env:SYSTEMWORKS_LICENSE_PUBLIC_KEY_B64) {
        $env:SYSTEMWORKS_LICENSE_PUBLIC_KEY_B64 = (Get-Content (Join-Path $project "packaging/staging-public-key.txt") -Raw).Trim()
    }
    cargo test --release --locked
    if ($LASTEXITCODE) { throw 'Tests failed. Desktop delivery stopped.' }
    cargo build --release --locked
    if ($LASTEXITCODE) { throw 'Build failed. Desktop delivery stopped.' }

    $source = Join-Path $project 'target/release/SystemWorks.exe'
    $next = (Get-FileHash -LiteralPath $source).Hash
    $record = Join-Path $stateDir 'verified-hashes.txt'
    $trusted = @(if (Test-Path -LiteralPath $record) { Get-Content -LiteralPath $record })
    $previous = if (Test-Path -LiteralPath $destination) {
        $attributes = [IO.File]::GetAttributes($destination)
        if ($attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Unexpected link at the desktop destination.' }
        (Get-FileHash -LiteralPath $destination).Hash
    }
    if ($previous -and $previous -ne $next -and $previous -notin $trusted) {
        throw 'An unrecognized executable occupies the desktop destination.'
    }
    if ($next -notin $trusted) { Add-Content -LiteralPath $record -Value $next }
    [IO.File]::WriteAllText((Join-Path $stateDir 'pending.sha'), $next)
    if ($previous -ne $next) {
        $staged = Join-Path $desktop ("SystemWorks-" + [guid]::NewGuid() + '.tmp')
        try {
            [IO.File]::Copy($source, $staged, $false)
            if ((Get-FileHash -LiteralPath $staged).Hash -ne $next) { throw 'Staging checksum mismatch.' }
            [IO.File]::Move($staged, $destination, $true)
        } catch {
            if (!(Get-Process -Name SystemWorks -ErrorAction SilentlyContinue | Where-Object Path -eq $destination)) {throw}
            $pending = Join-Path $stateDir ("pending-" + $next + ".exe")
            [IO.File]::Copy($source,$pending,$true)
            if ((Get-FileHash -LiteralPath $pending).Hash -ne $next) {throw 'Pending update failed verification.'}
            $worker = Join-Path $PSScriptRoot 'complete-desktop-update.ps1'
            $argsList = @('-NoProfile','-File',('"'+$worker+'"'),'-Sha256',$next)
            Start-Process -FilePath (Get-Process -Id $PID).Path -ArgumentList $argsList -WindowStyle Hidden
            Write-Output "Verified update queued until the desktop application closes: $next"
            return
        } finally {
            if ([IO.File]::Exists($staged)) { [IO.File]::Delete($staged) }
        }
    }
    if ((Get-FileHash -LiteralPath $destination).Hash -ne $next) { throw 'Desktop verification failed.' }
    Write-Output "Verified desktop executable: $destination  SHA256 $next"
} finally {
    Pop-Location
    $lock.Dispose()
}
