param([string]$Binary = "$PSScriptRoot\dist\storageos")
. "$PSScriptRoot\common.ps1"
Assert-Recovery
$Binary = (Resolve-Path -LiteralPath $Binary).Path
$manifest = Join-Path (Split-Path -Parent $Binary) 'SHA256SUMS'
if (-not (Test-Path -LiteralPath $manifest)) { throw 'SHA256SUMS missing beside binary. Extract the ARM64 build artifact.' }
$expected = (Get-Content -LiteralPath $manifest -TotalCount 1) -split '\s+'
if ($expected[0] -notmatch '^[0-9a-fA-F]{64}$' -or (Get-FileHash -Algorithm SHA256 -LiteralPath $Binary).Hash -ne $expected[0]) { throw 'ARM64 artifact hash mismatch.' }
# mkdir without -p: reject an existing directory or symlink, do not overwrite.
Invoke-Adb shell mkdir -m 700 $script:Remote
Invoke-Adb push $Binary "$script:Remote/storageos"
foreach ($f in @('launch.sh','session.sh')) { Invoke-Adb push "$PSScriptRoot\scripts\$f" "$script:Remote/$f" }
Invoke-Adb shell chmod 700 "$script:Remote/storageos"
Invoke-Adb shell "$script:Remote/storageos" probe | Tee-Object -FilePath "$PSScriptRoot\probe-result.txt"
Write-Host 'Saved probe-result.txt. Setup is only needed once per recovery boot.'
