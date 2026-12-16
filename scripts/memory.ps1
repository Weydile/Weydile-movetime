# Compare idle private working sets of the app and its descendants on the same runner.
$ErrorActionPreference = 'Stop'
function Measure-MoveTime([string]$Exe) {
    $app = Start-Process -FilePath $Exe -PassThru
    try {
        Start-Sleep 12
        $app.Refresh()
        if ($app.HasExited -or $app.MainWindowTitle -ne 'MoveTime' -or !(Test-Path (Join-Path (Split-Path $Exe) 'MoveTime.json'))) {
            throw "No running dashboard for $Exe"
        }
        $processes = Get-CimInstance Win32_Process
        $ids = @($app.Id)
        do {
            $children = @($processes | Where-Object { $_.ParentProcessId -in $ids -and $_.ProcessId -notin $ids })
            $ids += @($children | ForEach-Object { $_.ProcessId })
        } while ($children.Count)
        $samples = 1..3 | ForEach-Object {
            $mem = Get-CimInstance Win32_PerfFormattedData_PerfProc_Process | Where-Object { $_.IDProcess -in $ids }
            if (!$mem) { throw 'No memory counters' }
            ($mem | Measure-Object WorkingSetPrivate -Sum).Sum / 1MB
            Start-Sleep 2
        }
        $mb = [math]::Round(($samples | Sort-Object)[1],1)
        Write-Host "$Exe processes=$($ids.Count) private working set=$mb MiB"
    } finally {
        if (!$app.HasExited) { Stop-Process -Id $app.Id }
    }
}
Measure-MoveTime '.\baseline\MoveTime.exe'
Measure-MoveTime '.\MoveTime.exe'
