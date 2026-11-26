$ErrorActionPreference = 'Stop'
$script:Adb = (Get-Command adb -ErrorAction Stop).Source
$script:Remote = '/tmp/storageos-v02'
function Invoke-Adb {
    & $script:Adb @args
    if ($LASTEXITCODE -ne 0) { throw "ADB failed ($LASTEXITCODE): $args" }
}
function Assert-Recovery {
    $state = (Invoke-Adb get-state | Out-String).Trim()
    if ($state -notin @('device','recovery')) { throw 'Connect one TWRP device, not Odin Download Mode.' }
    $device = (Invoke-Adb shell getprop ro.product.device | Out-String).Trim()
    $build = (Invoke-Adb shell getprop ro.build.product | Out-String).Trim()
    $twrp = (Invoke-Adb shell getprop ro.twrp.version | Out-String).Trim()
    $uid = (Invoke-Adb shell id -u | Out-String).Trim()
    if (($device -ne 'star2lte' -and $build -ne 'star2lte') -or -not $twrp -or $uid -ne '0') { throw 'Root TWRP on star2lte required.' }
    $tmp = (Invoke-Adb shell readlink -f /tmp | Out-String).Trim()
    if ($tmp -ne '/tmp') { throw 'Unexpected /tmp symlink.' }
    $mounts = @(Invoke-Adb shell cat /proc/mounts)
    $mountCandidates = @($mounts | ForEach-Object { $p = $_ -split '\s+'; if ($p.Count -ge 3 -and ($p[1] -eq '/' -or $script:Remote -eq $p[1] -or $script:Remote.StartsWith($p[1] + '/'))) { [pscustomobject]@{Path=$p[1]; Type=$p[2]} } } | Sort-Object {$_.Path.Length} -Descending)
    if (-not $mountCandidates.Count -or $mountCandidates[0].Type -notin @('tmpfs','ramfs','rootfs')) { throw 'RAM filesystem not verified.' }
}
