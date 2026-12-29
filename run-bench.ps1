# Times each module as the town grows, and keeps Windows awake while it does.
#
#   powershell -ExecutionPolicy Bypass -File run-bench.ps1
#
# The village has 100 people, so sizes 1, 3, 10, 30 and 100 are 100 to 10,000 citizens.
# The largest sizes may take very long: stop with Ctrl+C, what was printed is in the log.
param(
    [string]$Experiment = "experiments/whole.json",
    [string]$Sizes = "1,3,10,30,100"  # a string: -File does not pass lists
)
Set-Location $PSScriptRoot
$list = @($Sizes -split "[ ,]+" | Where-Object { $_ })
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
cargo build --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$sleep = Add-Type -PassThru -Name Sleep -Namespace Win32 -MemberDefinition '[DllImport("kernel32.dll")] public static extern uint SetThreadExecutionState(uint flags);'
[void]$sleep::SetThreadExecutionState([uint32]"0x80000001")

New-Item -ItemType Directory -Force results/bench | Out-Null
$log = "results/bench/$(Get-Date -Format 'yyyy-MM-dd-HHmmss').log"
$cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name
"$Experiment, sizes $($list -join ' '), $cpu, commit $(git rev-parse --short HEAD)" | Tee-Object -FilePath $log
.\target\release\livesocialsim.exe bench $Experiment $list | Tee-Object -FilePath $log -Append
"Finished with exit code $LASTEXITCODE." | Tee-Object -FilePath $log -Append
[void]$sleep::SetThreadExecutionState([uint32]"0x80000000")
Write-Host "Log: $log"
