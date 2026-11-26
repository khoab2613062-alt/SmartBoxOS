param([ValidateSet(64,128,256,512,1024)][int]$Size=64,[ValidateRange(30,600)][int]$Seconds=120,[switch]$ConfirmRamOnly,[switch]$WriteRam)
. "$PSScriptRoot\common.ps1"
if (-not $ConfirmRamOnly) { throw 'Explicit -ConfirmRamOnly required. ADB temporarily disconnects.' }
Assert-Recovery
$mode = if ($WriteRam) { 'rw-ram-only' } else { 'ro' }
Write-Host "Testing $Size MiB RAM disk, $mode, $Seconds seconds after USB binding. No UFS partition exposed."
Invoke-Adb shell sh "$script:Remote/launch.sh" $Size $Seconds $mode
Write-Host 'Wait for disk S9RAMTEST. ADB disconnect is expected. Safely eject before timeout if writing. If ADB does not return, reboot recovery with hardware keys.'
