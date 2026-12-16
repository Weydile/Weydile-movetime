# Exercise the Windows message loop with a disposable journal.
param([switch]$ToTray)

$ErrorActionPreference = 'Stop'
Add-Type -Name Window -Namespace MoveTime -MemberDefinition @'
[System.Runtime.InteropServices.DllImport("user32.dll")]
public static extern bool ShowWindowAsync(System.IntPtr hWnd, int command);
[System.Runtime.InteropServices.DllImport("user32.dll")]
public static extern bool IsIconic(System.IntPtr hWnd);
[System.Runtime.InteropServices.DllImport("user32.dll")]
public static extern bool IsWindowVisible(System.IntPtr hWnd);
[System.Runtime.InteropServices.DllImport("user32.dll")]
public static extern int GetWindowLongW(System.IntPtr hWnd, int index);
'@
$dir = New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP ([guid]::NewGuid()))
Copy-Item .\MoveTime.exe $dir
$due = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds() + 12000
@{cfg=@{sound=$false}; due=$due; paused=0; entries=@()} |
    ConvertTo-Json | Set-Content (Join-Path $dir 'MoveTime.json') -Encoding utf8NoBOM
$app = Start-Process -FilePath (Join-Path $dir 'MoveTime.exe') -PassThru
try {
    Start-Sleep 3
    $app.Refresh()
    $handle = $app.MainWindowHandle
    if (!$handle -or $app.HasExited) { throw 'Window did not open' }
    if ($ToTray) {
        if (!$app.CloseMainWindow()) { throw 'Failed to request window close' }
        Start-Sleep 3
        if ($app.HasExited -or [MoveTime.Window]::IsWindowVisible($handle)) {
            throw 'Closing the window must hide it and leave MoveTime running'
        }
    } else {
        [void][MoveTime.Window]::ShowWindowAsync($handle, 6)
        Start-Sleep 3
        if (![MoveTime.Window]::IsIconic($handle)) { throw 'Failed to minimize' }
        $mem = Get-CimInstance Win32_PerfFormattedData_PerfProc_Process | Where-Object { $_.IDProcess -eq $app.Id }
        Write-Host "Minimized private working set=$([math]::Round($mem.WorkingSetPrivate / 1MB,1)) MiB"
    }
    Start-Sleep 9
    if ($app.HasExited -or ![MoveTime.Window]::IsWindowVisible($handle) -or
        [MoveTime.Window]::IsIconic($handle) -or !([MoveTime.Window]::GetWindowLongW($handle, -20) -band 8)) {
        throw 'Reminder failed to restore the window as topmost'
    }
    Write-Host 'Reminder restored and topmost'
} finally {
    if (!$app.HasExited) { Stop-Process -Id $app.Id }
    $app.WaitForExit()
}
