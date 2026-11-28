#Requires -Version 7.2
param([Parameter(Mandatory)][ValidatePattern('^[A-Fa-f0-9]{64}$')][string]$Sha256)
$ErrorActionPreference = 'Stop'
$project = (Resolve-Path "$PSScriptRoot/..").Path
$dir = Join-Path $project '.artifacts/desktop-delivery'
$staged = Join-Path $dir ("pending-" + $Sha256 + ".exe")
$desktopExe = Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'SystemWorks.exe'
if ((Get-FileHash -LiteralPath $staged).Hash -ne $Sha256) { throw 'Staged file failed verification.' }
while ($true) {
    $running = @(Get-Process -Name SystemWorks -ErrorAction SilentlyContinue | Where-Object Path -eq $desktopExe)
    if ($running.Count) { $running | Wait-Process -ErrorAction SilentlyContinue }
    $lock = $null
    try {
        $lock = [IO.File]::Open((Join-Path $dir 'publish.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
        $trusted = @(Get-Content -LiteralPath (Join-Path $dir 'verified-hashes.txt'))
        if ((Get-Content -LiteralPath (Join-Path $dir 'pending.sha') -Raw).Trim() -ne $Sha256) { break }
        if ($Sha256 -notin $trusted -or (Get-FileHash -LiteralPath $staged).Hash -ne $Sha256) {throw 'Unexpected update.'}
        $current = Get-Item -LiteralPath $desktopExe
        if (($current.Attributes -band [IO.FileAttributes]::ReparsePoint) -or (Get-FileHash $current.FullName).Hash -notin $trusted) {throw 'Unexpected desktop target.'}
        [IO.File]::Move($staged, $desktopExe, $true)
        if ((Get-FileHash -LiteralPath $desktopExe).Hash -ne $Sha256) {throw 'Desktop verification failed.'}
        [IO.File]::WriteAllText((Join-Path $dir 'last-completed.sha'),$Sha256)
        break
    } catch [System.IO.IOException] {
        Start-Sleep -Seconds 2
    } catch [System.UnauthorizedAccessException] {
        if (!(Get-Process -Name SystemWorks -ErrorAction SilentlyContinue | Where-Object Path -eq $desktopExe)) {throw}
    } finally { if ($lock) {$lock.Dispose()} }
}
