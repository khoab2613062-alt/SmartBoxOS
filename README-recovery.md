# S9+ StorageOS — Recovery MVP (bundled in SmartBoxOS v0.3)

MVP chạy headless trong TWRP cho Samsung Galaxy S9+ Exynos (`star2lte`), RAM 6 GB, UFS 256 GB, bootloader đã mở. Không chạy Android Framework, không cần màn hình. **Đây là mã nguồn và công cụ build, chưa phải firmware Odin và chưa có binary đã biên dịch trong ZIP.**

## Đã triển khai trong mã nguồn

- `storageos` Rust ARM64: probe UDC, block inventory, RAM, pin, nhiệt; tạo FAT16 RAM disk 64/128/256/512/1024 MiB, gồm README và BENCH.BIN với dữ liệu thực đã cấp phát.
- Điều phối USB Mass Storage BOT qua Linux ConfigFS, `ro` mặc định; ghi chỉ khi chọn `rw-ram-only`. Không có tham số xuất thiết bị block. Giữ `nofua=0` (không bỏ qua FUA), dù RAM disk vốn không lưu trữ vĩnh viễn.
- Tạm unbind đúng một gadget ADB đã nhận dạng, bind gadget thử nghiệm, log `state/current_speed/maximum_speed` mỗi 5 giây; cố phục hồi binding ADB khi kết thúc hoặc có lỗi bình thường. Không bảo đảm khôi phục nếu kernel crash, bị kill hoặc vendor USB init can thiệp. Nếu lỗi, reboot recovery bằng phím cứng.
- Cache policy Rust: đề xuất read-cache tối đa 3 GiB theo RAM còn trống, giữ write-cache ở 0. **Chỉ advisory, chưa thực thi cache UFS.** Dừng thử nếu pin báo dưới 15% hoặc battery temp báo từ 450 (đơn vị 0,1°C chuẩn Linux; driver dùng đơn vị khác có thể gây dừng sớm). Nếu sensor không đọc được thì chỉ log unknown. Không thay đổi CPU, UFS, thermal driver hay mức sạc.
- Windows scripts, GitHub Actions, build ARM64 musl static, kiểm tra ELF và hash, unit tests, QEMU smoke test. CI chưa chạy ở môi trường tạo gói.

## 1. Build trên GitHub Actions (khuyến nghị)

1. Giải nén ZIP. Tạo repo GitHub riêng hoặc công khai (chỉ source, không có dữ liệu máy). Upload **nội dung** thư mục S9-SmartBoxOS-v0.3, bao gồm thư mục ẩn `.github` và `Cargo.lock`. Dùng Git nếu giao diện upload bỏ qua `.github`.
2. Mở Actions → Build SmartBoxOS ARM64 → Run workflow. Workflow cũng chạy khi push lên main/master. Kiểm tra tất cả bước thành công. Nếu không, gửi log build; không dùng binary chưa rõ nguồn.
3. Tải artifact `smartboxos-v0.3-arm64`. Giải nén các file `storageos`, `buildbox`, `SHA256SUMS`, `qemu-probe.txt` vào thư mục `dist` cạnh `setup.ps1`. Không có phần mở rộng `.exe` vì binary dành cho S9+ ARM64 Linux.

Hoặc build trong WSL2 Ubuntu x86_64 với Rustup đã cài, `file`, `binutils`, `ca-certificates`:

```bash
bash scripts/build-arm64.sh
```

Script dùng Rust 1.85.1, target `aarch64-unknown-linux-musl` và linker `rust-lld`, chạy unit tests trước, kiểm tra static ELF sau. Toolchain được tải trong môi trường build có mạng. QEMU chỉ kiểm tra binary chạy được trên ARM64 userspace, không thay thế test S9+.

## 2. Chuẩn bị máy

- Pin tốt, không phồng; cáp có dây SuperSpeed, cổng PC USB 3.x. Có firmware Samsung gốc đúng model/bootloader để cứu hộ nếu cần.
- Cài Samsung USB Driver, Odin và Android SDK Platform Tools, thêm adb vào PATH: https://developer.android.com/tools/releases/platform-tools
- Nếu chưa có TWRP, xác nhận model `star2lte` và file recovery tương thích trước khi flash. Trang chính thức: https://twrp.me/samsung/samsunggalaxys9plus.html. Không dùng `starlte` hay Snapdragon. Không chọn Re-Partition hoặc PIT. Việc flash recovery có rủi ro riêng; gói này không chứa hoặc tự flash recovery. Không wipe/format nếu chưa sao lưu.
- Download Mode (Odin) không phải ADB. Vào TWRP bằng Volume Up + Bixby + Power. Nếu đang Download Mode, giữ Volume Down + Power đến lúc reboot rồi chuyển ngay tổ hợp recovery. Xác nhận `adb devices -l` nhận đúng một máy. Nếu không nhận, dừng; không thao tác mù trên màn hình hỏng.

## 3. Cài tạm vào RAM và probe

Mở PowerShell trong thư mục dự án:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\setup.ps1
```

Script xác minh thiết bị, TWRP, root, filesystem RAM, checksum artifact; tạo thư mục riêng dưới `/tmp`, gửi binary và chạy probe. Chỉ cần setup một lần mỗi lần boot recovery. Nếu báo thư mục đã tồn tại, không xóa mù; reboot recovery để dọn RAM rồi setup lại. Gửi `probe-result.txt` trước khi thử USB. Nếu không có ConfigFS, đúng một UDC, gadget ADB ConfigFS hoặc mass_storage hỗ trợ thì không tiếp tục.

## 4. Test USB chỉ đọc (sau khi probe được kiểm tra)

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\test.ps1 -ConfirmRamOnly -Size 64 -Seconds 120
```

ADB sẽ tạm mất kết nối. Ổ `S9RAMTEST` có README.TXT và BENCH.BIN. Không Initialize hoặc Format disk nếu Windows không hiện volume. Sau 120 giây kể từ khi bind thành công, chương trình cố trả ADB lại; thời gian tạo RAM disk không tính vào timeout. Nếu mất ADB không trở lại, reboot recovery bằng phím cứng; log RAM mất khi reboot.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\collect.ps1
```

Gửi `usb-test-result.txt`. `current_speed=super-speed` mới xác nhận đàm phán SuperSpeed; `maximum_speed` chỉ là khả năng của controller.

## 5. Test hiệu năng RAM (không phải UFS)

Sau khi test 64 MiB ổn định, thử 512 MiB hoặc 1024 MiB (cần đủ MemAvailable). Dùng cửa sổ PowerShell thứ hai trong thời gian USB đang bind:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\test.ps1 -ConfirmRamOnly -Size 512 -Seconds 240
# Đổi E thành ký tự ổ S9RAMTEST đã kiểm tra:
powershell -NoProfile -ExecutionPolicy Bypass -File .\read-benchmark.ps1 -DriveLetter E
```

Công cụ đọc BENCH.BIN và báo MB/s theo hệ thập phân; đọc có host filesystem cache, số liệu lần đầu không đảm bảo loại hết cache. Không gọi đó là tốc độ ghi/đọc UFS. Muốn đo transport chính xác dùng benchmark direct/unbuffered I/O trên host và đối chiếu USB link. Có thể test ghi RAM riêng với `-WriteRam`; mọi dữ liệu trong ổ thử sẽ mất khi timeout/reboot, do đó chỉ dùng file thử, eject trước timeout. Không benchmark ghi trên bất kỳ ổ nào khác. Không cắm thêm thiết bị ADB khác trong test.

## 6. Lộ trình sau khi nhận log thật

- Kiểm tra kernel 4.9 vendor config, Device Tree, boot/recovery image header, USB PHY, UFS link, sức khỏe pin. Nếu gadget legacy hoặc không hỗ trợ SuperSpeed, cần chỉnh kernel, không tự đoán cấu hình.
- Build initramfs Linux độc lập chứa binary Rust, thiết lập devtmpfs/proc/sysfs/configfs và UDC role; thêm chế độ cứu hộ không cần màn hình. Cần kernel + DTB đúng firmware/bootloader; chỉ đóng gói Odin khi đã xác nhận. TWRP MVP không phải bước này.
- Cache: giữ data path USB/UFS trong kernel (DMA, USB gadget, page cache nếu backing file buffered). Rust quản lý policy. Đo baseline BOT và read-ahead trước khi chỉnh CPU/UFS; chỉ cân nhắc UASP nếu UDC có streams, TCM gadget và host tương thích. Không đảm bảo tốc độ 350–450 MB/s.
- Chỉ xuất backing file riêng không mount đồng thời hoặc phân vùng đã xác nhận/sao lưu, không bao giờ xuất toàn bộ UFS hay EFS/bootloader/PIT. Read cache trước; writeback cần tôn trọng FLUSH/FUA, kiểm tra mất nguồn/cáp, pin yếu, crash, ghi dài vượt cache. Pin không bảo vệ dữ liệu còn trên PC hoặc RAM khi kernel crash. Không ép xung NAND/UFS ngoài giới hạn đã kiểm chứng.

## Nguồn kỹ thuật

- Linux Mass Storage: https://docs.kernel.org/usb/mass-storage.html
- Linux Gadget ConfigFS: https://docs.kernel.org/usb/gadget_configfs.html
- Rust target support: https://doc.rust-lang.org/rustc/platform-support.html
- TWRP: https://twrp.me/samsung/samsunggalaxys9plus.html

## Tình trạng kiểm thử

Đã kiểm tra cú pháp shell, YAML parse và mô hình hình học FAT16 của tất cả dung lượng bằng Python. Mã Rust có unit tests nhưng chưa chạy vì môi trường tạo ZIP không có rustc/cargo và không truy cập được máy chủ toolchain. Chưa kiểm thử PowerShell, ConfigFS vendor, firmware hoặc S9+ thật. VID/PID thử nghiệm Linux Gadget, không phải allocation cho sản phẩm thương mại. Không chứa firmware hoặc binary chưa được build.
