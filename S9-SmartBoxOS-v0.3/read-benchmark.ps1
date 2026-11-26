param([Parameter(Mandatory=$true)][ValidatePattern('^[a-zA-Z]$')][string]$DriveLetter)
$ErrorActionPreference='Stop'
$volume = Get-Volume -DriveLetter $DriveLetter
if ($volume.FileSystemLabel -ne 'S9RAMTEST') { throw 'Refusing: volume label must be S9RAMTEST.' }
$p = "${DriveLetter}:\BENCH.BIN"
$f = [IO.File]::Open($p,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
$buffer = New-Object byte[] (4*1024*1024)
$bytes=0L
$sw=[Diagnostics.Stopwatch]::StartNew()
try { while (($n=$f.Read($buffer,0,$buffer.Length)) -gt 0) { $bytes += $n } } finally { $f.Dispose(); $sw.Stop() }
[pscustomobject]@{Bytes=$bytes;Seconds=[math]::Round($sw.Elapsed.TotalSeconds,3);MBps=[math]::Round($bytes/1000000/$sw.Elapsed.TotalSeconds,2);Note='Buffered host read; first pass is more informative; not UFS speed.'}
