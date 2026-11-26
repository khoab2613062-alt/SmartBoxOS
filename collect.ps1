. "$PSScriptRoot\common.ps1"
Assert-Recovery
Invoke-Adb pull "$script:Remote/session.log" "$PSScriptRoot\usb-test-result.txt"
Get-Content "$PSScriptRoot\usb-test-result.txt"
