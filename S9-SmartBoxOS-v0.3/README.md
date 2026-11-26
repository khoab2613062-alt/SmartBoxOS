# S9+ SmartBoxOS v0.3 — Rust / Storage + BuildBox

Target: Samsung Galaxy S9+ Exynos (`star2lte`), bootloader unlocked, damaged screen, 6 GB RAM, 256 GB UFS. **Source package, not a flashable firmware; no compiled binary.** No NAS or cloud server. No repartition, no format, no UFS write from recovery MVP.

## Components and limitations

| Component | Status |
|---|---|
| StorageOS | Recovery MVP carried forward from v0.2; RAM-only USB BOT, read-only by default; test on device still required |
| BuildBox | New Rust CLI for Cargo and CMake builds on an already booted ARM64 Linux distribution; source, not validated on phone |
| SSH/SFTP | Standard OpenSSH, installed/configured separately on Linux; no custom network listener |
| Resource control | At most 3 compiler jobs, estimated from MemAvailable, refuse build under 1792 MiB, one CLI job at a time via flock; no hard RAM limit |
| Compilation cache | Optional sccache, 8G configured size; must be installed separately; toolchain and normal build outputs not included in cache cap |
| Storage/Build mode switching | Not implemented; recovery and full Linux currently separate environments |
| UFS data cache, UASP, dashboard, thermal management for build | Not implemented; existing recovery battery guard only |
| Odin image | Not included; requires validated kernel, DTB, boot image layout, and Linux root filesystem |

BuildBox runs trusted local project scripts with normal user permissions; it is not a sandbox or hosted CI service. Do not accept arbitrary remote users or untrusted repositories. Use SSH keys on a trusted local network; do not expose SSH to the Internet. Use a separate unprivileged build account. Do not run continuous builds on a swollen or unhealthy battery. The Linux port must support battery and thermal monitoring before sustained loads.

## 1. Build the two ARM64 binaries

### GitHub Actions

Upload the complete source to your repository, including `.github`, `Cargo.lock`, `src/bin` and `scripts`. Open Actions → **Build SmartBoxOS ARM64** → Run workflow. Download the artifact `smartboxos-v0.3-arm64` only if all steps succeed. Extract files to `dist/` next to `setup.ps1`. The workflow runs native Rust tests, static ARM64 build, ELF checks and QEMU userspace smoke tests; these do not test S9+ hardware.

### WSL2 Ubuntu (x86_64)

Install Rustup from https://rustup.rs/ and `file`, `binutils`, `ca-certificates`. In the extracted project:

```bash
bash scripts/build-arm64.sh
```

The script installs Rust 1.85.1 and the ARM64 musl target, runs unit tests, compiles both binaries and creates checksums. Network access required for toolchain setup. `dist/storageos` runs in recovery, `dist/buildbox` runs on full Linux; neither is a Windows executable or Odin image.

## 2. Test the USB storage subsystem first

Use `README-recovery.md` for the complete procedure. On Windows, after the ARM64 artifact is extracted, connect the phone already running compatible TWRP and run:

```powershell
adb devices -l
powershell -NoProfile -ExecutionPolicy Bypass -File .\setup.ps1
```

Send `probe-result.txt` for review before running any USB test. Once compatibility is confirmed, use `test.ps1 -ConfirmRamOnly -Size 64 -Seconds 120`. Only a temporary RAM-backed disk is exported. If ADB does not return, use physical keys to reboot recovery; never format an unknown Windows disk. Download Mode is not a substitute for TWRP/ADB. No UFS partition is exposed or formatted by this package.

## 3. Install BuildBox on full ARM64 Linux (not TWRP)

Requires an independently installed, tested Debian/Ubuntu-compatible ARM64 environment with SSH connectivity. The phone-specific Linux boot image/rootfs is not provided in this release. Do not flash generic desktop Linux images. Do not attempt this in TWRP.

On the phone, install system packages as administrator only if you intend to use a Debian/Ubuntu distribution:

```bash
sudo bash buildbox/install-tools-debian.sh --install-tools
```

Set up Rustup for the ordinary build user using https://rustup.rs/ (check toolchain requirements of each project), and optionally install sccache from a trusted source. Configure OpenSSH keys and verify a second SSH session before disabling password login. The installer does not configure networking or open ports itself; distro package defaults can start sshd. Restrict access using the local firewall. Copy the source folder and its `dist/` to the phone via SCP, then as the unprivileged build user:

```bash
bash buildbox/install-user.sh ./dist
~/.local/bin/buildbox status
```

The installer verifies the artifact hashes and installs `buildbox` in `~/.local/bin`, creates `~/buildbox/projects` and `~/buildbox/cache`. It does not alter partition tables. Ensure the filesystem housing this workspace has enough free space.

### Build a Rust project over SSH

Replace `builder` and `S9_IP` with your configured Linux username and IP address. Run from the PC (Windows OpenSSH or Linux):

```bash
ssh builder@S9_IP '~/.local/bin/buildbox init'
scp -r ./my-app builder@S9_IP:buildbox/projects/
ssh builder@S9_IP '~/.local/bin/buildbox build cargo my-app'
scp builder@S9_IP:buildbox/projects/my-app/target/release/my-app ./my-app-arm64
```

The source must have a Cargo.lock committed, and binary name may differ. Cargo outputs may differ if the project sets a custom target-dir. Rust target is the native Linux target of the installed toolchain, **not Android APK**. Cross-compiling APK requires an Android-compatible SDK/NDK, Gradle/JDK and tools that actually run on ARM64 Linux; not supplied here. Test APKs in Android separately.

For trusted CMake projects, use `buildbox build cmake my-app`; output is in `.buildbox-cmake` inside project. BuildBox sets a max of 3 jobs and uses an advisory lock; processes outside BuildBox are not controlled, and individual compiler/linker jobs can still use too much RAM. It does not delete any projects/cache automatically. `sccache` is optional; cache reuse depends on compiler and build settings. Logs go to the SSH terminal; save them on the PC if needed. Never run builds as root.

## 4. Proposed space allocation (not applied)

See `docs/layout.toml`. Budget nominal 238.4 GiB: 128 GiB USB image, 88 GiB build tools and workspace, 6 GiB Linux, 16.4 GiB stock partitions/reserve. Actual usable UFS user LUN capacity and existing layout may differ. Measure first; adjust budget downward if needed. Prefer a dedicated image within a backed-up filesystem or verified data partition; do not modify PIT/EFS/bootloader. USB image must not be mounted locally while exported writable. No write-back RAM cache enabled until durability is proven. No NAS.

## 5. Verification performed for this package

Shell scripts pass `bash -n`; YAML and TOML parse; version and archive manifest checked. Rust compiler and ARM64 target not installed in package-generation environment; toolchain host DNS failed. No cargo tests/build, QEMU, Windows PowerShell, real USB or phone tests executed here. CI is provided but has not been run. No speed benchmark claimed. Next gate: obtain recovery probe, verify `current_speed=super-speed`, then select exact Linux kernel/DTB and boot method, validate rootfs and thermal/power, before allocating any persistent storage.
