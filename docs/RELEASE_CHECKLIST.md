# Release Verification Checklist (MSVC & Packaging)

> Checklist chuẩn hóa để nghiệm thu mỗi bản phát hành `v*` sau `v1.1.0`.

## 1. Pre-Tag Gate (Local)

- [ ] `cargo fmt --all -- --check` pass (`0` diff).
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` pass (`0` warnings).
- [ ] `cargo test --workspace` pass 100% (`0` failed, `0` ignored).
- [ ] `cargo build --release -p meomeo-win` pass và dung lượng `target\release\meomeo.exe` `< 4 MiB`.
- [ ] Chạy script Live `--portable` E2E:
  ```powershell
  powershell -ExecutionPolicy Bypass -File scripts/run_live_e2e.ps1
  ```
  Xác nhận **6/6 PASS** (`TC01`, `TC02`, `TC04`, `TC06`, `TC14`, `TC19`), `0 crash.log` và `0` GDI leak.
- [ ] Đã bump version đồng bộ (`Cargo.toml` các crate, `Cargo.lock`, `assets/app.manifest`, `packaging/scoop/meomeo.json`, `packaging/winget/minhnguyenndtm.MeoMeo/*.yaml`) và gắn tag `vX.Y.Z`.

## 2. Post-CI MSVC Verification (GitHub Release `v*`)

- [ ] Kiểm tra GitHub Actions workflow `.github/workflows/build.yml` trên tag `vX.Y.Z` xanh hoàn toàn (MSVC `fmt`, `clippy`, `test`, `build --release`, size guard `< 4 MiB`).
- [ ] Tải về từ GitHub Release đủ 4 asset:
  - `MeoMeo-Windows-x64.exe`
  - `MeoMeo-Windows-x64.exe.sha256`
  - `MeoMeo-Windows-x64-Portable.zip`
  - `MeoMeo-Windows-x64-Portable.zip.sha256`
- [ ] Đối chiếu checksum SHA-256 cục bộ khớp 100% với nội dung trong 2 tệp `.sha256`:
  ```powershell
  Get-FileHash MeoMeo-Windows-x64.exe -Algorithm SHA256
  Get-FileHash MeoMeo-Windows-x64-Portable.zip -Algorithm SHA256
  ```
- [ ] Chạy thử bản phát hành liền trước (VD: `v1.1.0`) trong thư mục cô lập với `--portable`, mở **Cài đặt → Chung → Kiểm tra cập nhật** (*Settings → General → Check for updates*) để nghiệm thu trọn luồng:
  - Tải asset MSVC mới từ GitHub Releases API
  - Xác thực SHA-256
  - Tự thay thế `.exe` và khởi động lại với `--updated` (giữ nguyên `--portable`)

## 3. Field Display & Packaging

- [ ] Kiểm tra trực quan trên màn hình `1366×768 @ 125%`:
  - Cửa sổ **Cài đặt** (*Settings*) không bị cắt đáy/mép trên vùng làm việc (`rcWork`).
  - Tab **Pomodoro** hiển thị nhãn tiếng Việt có dấu (`T2`..`CN`, `Chưa có phiên nào`, tiêu đề, số phiên) sắc nét qua GDI.
- [ ] Backfill SHA-256 thực tế từ CI vào manifest phân phối và commit lên `main`:
  - `packaging/scoop/meomeo.json`
  - `packaging/winget/minhnguyenndtm.MeoMeo/minhnguyenndtm.MeoMeo.installer.yaml`
