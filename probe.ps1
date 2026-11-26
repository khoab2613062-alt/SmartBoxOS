. "$PSScriptRoot\common.ps1"
Assert-Recovery
Invoke-Adb shell "$script:Remote/storageos" probe | Tee-Object -FilePath "$PSScriptRoot\probe-result.txt"
