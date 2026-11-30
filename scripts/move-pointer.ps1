# Moves the pointer to a screen position (in the coordinates scripts/visible-windows.ps1
# prints). For checks of pointer-dependent behaviour.
#   powershell -File scripts/move-pointer.ps1 -X 1880 -Y 830
param([int]$X, [int]$Y)
Add-Type -AssemblyName System.Windows.Forms
[System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point($X, $Y)
