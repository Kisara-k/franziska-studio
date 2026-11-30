# Checks that the desktop character lets clicks through where it is empty and takes them
# where the character is. Moves the pointer to points of the character window (given as
# fractions of its width and height) and reports whether Windows treats the window as
# click-through there. The pointer is put back afterwards.
#   powershell -File scripts/check-clickthrough.ps1 -Width 330 -Height 770
param([int]$Width, [int]$Height, [string]$ProcessName = "franziska-studio")

Add-Type -AssemblyName System.Windows.Forms
$rows = & powershell -NoProfile -File (Join-Path $PSScriptRoot "visible-windows.ps1") -ProcessName $ProcessName
$row = $rows | Where-Object { $_ -match "^${Width}x${Height} at=(-?\d+),(-?\d+) visible=True" } | Select-Object -First 1
if (-not $row) { "No visible ${Width}x${Height} window. Windows: $($rows -join '; ')"; exit 1 }
$null = $row -match "at=(-?\d+),(-?\d+)"
$left = [int]$Matches[1]; $top = [int]$Matches[2]
$before = [System.Windows.Forms.Cursor]::Position
$points = [ordered]@{
    "top-left corner (empty)"   = @(0.06, 0.04)
    "beside the legs (empty)"   = @(0.10, 0.80)
    "the orb"                   = @(0.50, 0.12)
    "the chest"                 = @(0.50, 0.42)
    "the legs"                  = @(0.50, 0.80)
}
foreach ($name in $points.Keys) {
    $p = $points[$name]
    [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point(($left + [int]($Width * $p[0])), ($top + [int]($Height * $p[1])))
    Start-Sleep -Milliseconds 450
    $now = & powershell -NoProfile -File (Join-Path $PSScriptRoot "visible-windows.ps1") -ProcessName $ProcessName |
        Where-Object { $_ -match "^${Width}x${Height} " } | Select-Object -First 1
    "{0,-26} {1}" -f $name, ($now -replace ".*(clickthrough=\w+)", '$1')
}
[System.Windows.Forms.Cursor]::Position = $before
