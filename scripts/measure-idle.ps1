# Measures idle CPU and memory of a running Franziska Studio process and its WebView2 child
# processes. CPU is the share of one logical processor over each interval.
#
#   powershell -File scripts/measure-idle.ps1 -ProcessId <pid> [-Runs 5] [-Seconds 10]
param(
    [Parameter(Mandatory = $true)][int]$ProcessId,
    [int]$Runs = 5,
    [int]$Seconds = 10
)

function Get-Tree([int]$Root) {
    $all = Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId
    $ids = New-Object System.Collections.Generic.List[int]
    $queue = New-Object System.Collections.Generic.Queue[int]
    $queue.Enqueue($Root)
    while ($queue.Count -gt 0) {
        $id = $queue.Dequeue()
        $ids.Add($id)
        foreach ($child in $all | Where-Object { $_.ParentProcessId -eq $id }) { $queue.Enqueue([int]$child.ProcessId) }
    }
    return $ids
}

function Get-Totals($Ids) {
    $cpu = 0.0; $memory = 0.0
    foreach ($id in $Ids) {
        $p = Get-Process -Id $id -ErrorAction SilentlyContinue
        if ($p) { $cpu += $p.TotalProcessorTime.TotalSeconds; $memory += $p.WorkingSet64 }
    }
    return @{ Cpu = $cpu; Memory = $memory }
}

$cpuRuns = @(); $memoryRuns = @()
for ($i = 0; $i -lt $Runs; $i++) {
    $ids = Get-Tree $ProcessId
    $before = Get-Totals $ids
    Start-Sleep -Seconds $Seconds
    $after = Get-Totals $ids
    $cpuRuns += [math]::Round(100 * ($after.Cpu - $before.Cpu) / $Seconds, 2)
    $memoryRuns += [math]::Round($after.Memory / 1MB, 0)
}
$sortedCpu = $cpuRuns | Sort-Object
$sortedMemory = $memoryRuns | Sort-Object
$middle = [int][math]::Floor($Runs / 2)
"processes=$((Get-Tree $ProcessId).Count) runs=$Runs interval=${Seconds}s"
"cpu_percent_of_one_core median=$($sortedCpu[$middle]) min=$($sortedCpu[0]) max=$($sortedCpu[-1])"
"working_set_mb median=$($sortedMemory[$middle]) min=$($sortedMemory[0]) max=$($sortedMemory[-1])"
