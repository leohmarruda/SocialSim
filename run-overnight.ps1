# Runs the overnight experiments and keeps Windows awake until they finish.
# No power settings are changed: the request ends with this window.
Set-Location $PSScriptRoot
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$sleep = Add-Type -PassThru -Name Sleep -Namespace Win32 -MemberDefinition '[DllImport("kernel32.dll")] public static extern uint SetThreadExecutionState(uint flags);'
[void]$sleep::SetThreadExecutionState([uint32]"0x80000001")

$files = "night-screen-children_first", "night-screen-adults_first", "night-screen-equal", "night-migration", "night-grid" |
    ForEach-Object { "experiments/$_.json" }
New-Item -ItemType Directory -Force results | Out-Null
$start = Get-Date
cargo run --release -- $files | Tee-Object -FilePath results/overnight.log
"Finished with exit code $LASTEXITCODE after $([math]::Round(((Get-Date) - $start).TotalHours, 1)) hours." |
    Tee-Object -FilePath results/overnight.log -Append
[void]$sleep::SetThreadExecutionState([uint32]"0x80000000")
