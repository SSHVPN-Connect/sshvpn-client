param(
    [Parameter(Mandatory)]
    [string]$InstallDir,
    [switch]$AfterServiceStop
)

$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath($InstallDir)
$names = @('ssh-tunnel', 'ssh-tunnel-awg', 'sing-box')

function Get-InstalledClientProcess {
    foreach ($process in @(Get-Process -Name $names -ErrorAction SilentlyContinue)) {
        try {
            # Never kill the SCM service or its children. Session zero is stopped via SCM.
            if ($process.SessionId -eq 0 -or $process.HasExited) { continue }
            $expected = Join-Path $root ($process.ProcessName + '.exe')
            $path = $process.Path
            if (!$path) {
                $path = (Get-CimInstance Win32_Process -Filter "ProcessId=$($process.Id)" -ErrorAction SilentlyContinue).ExecutablePath
            }
            if ($path -eq $expected -and !$process.HasExited) { $process }
        } catch [InvalidOperationException] {
            # It exited while we were enumerating it.
        }
    }
}

if (!$AfterServiceStop) {
    $notified = @()
    foreach ($process in @(Get-InstalledClientProcess)) {
        if ($process.ProcessName -ne 'ssh-tunnel') { continue }
        try {
            $name = "Local\SSHVPN-Connect.SshTunnel.Shutdown.$($process.Id)"
            $event = [Threading.EventWaitHandle]::OpenExisting($name, [Security.AccessControl.EventWaitHandleRights]::Modify)
            try {
                if ($event.Set()) { $notified += $process }
            } finally { $event.Dispose() }
        } catch [Threading.WaitHandleCannotBeOpenedException], [UnauthorizedAccessException], [InvalidOperationException] {
            # Older versions or another logon session may have no accessible shutdown event.
        }
    }
    $grace = [Diagnostics.Stopwatch]::StartNew()
    foreach ($process in $notified) {
        try { [void]$process.WaitForExit([Math]::Max(0, 12000 - [int]$grace.ElapsedMilliseconds)) }
        catch [InvalidOperationException] {}
    }
}

# Re-check after clean shutdown, and again after the network service has stopped.
$timer = [Diagnostics.Stopwatch]::StartNew()
do {
    foreach ($process in @(Get-InstalledClientProcess)) {
        try {
            if (!$process.HasExited) {
                $process.Kill()
                [void]$process.WaitForExit(1000)
            }
        } catch [InvalidOperationException] {
            # Process exited between enumeration and Kill.
        } catch [ComponentModel.Win32Exception] {
            if (!$process.HasExited -and $timer.ElapsedMilliseconds -gt 7500) { throw }
        }
    }
    $locked = $false
    if ($AfterServiceStop) {
        foreach ($file in @('ssh-tunnel.exe','ssh-tunnel-awg.exe','sing-box.exe','wintun.dll','libcronet.dll')) {
            $path = Join-Path $root $file
            if (![IO.File]::Exists($path)) { continue }
            try {
                $handle = [IO.File]::Open($path, 'Open', 'ReadWrite', 'None')
                $handle.Dispose()
            } catch [IO.IOException] {
                $locked = $true
            } catch [UnauthorizedAccessException] {
                $locked = $true
            }
        }
    }
    if (!$locked -and !(Get-InstalledClientProcess)) { exit 0 }
    Start-Sleep -Milliseconds 200
} while ($timer.ElapsedMilliseconds -lt 8000)
throw 'SSH Tunnel files are still in use.'
