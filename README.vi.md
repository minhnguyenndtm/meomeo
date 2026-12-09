# MeoMeo

[English](README.md) · **Tiếng Việt**

Chú mèo pixel native siêu nhẹ cho Windows (~1.8 MB): ngồi sau bàn phím cơ RGB nằm ngang gõ bằng cả 2 tay theo thao tác thật của bạn khi làm việc hoặc chơi game — đeo tai nghe lắc lư nghe nhạc khi bạn nghỉ tay, và tự nhảy xuống đi dạo, nằm ngủ trên màn hình.

<p align="center">
  <img src="docs/screenshots/desk_idle.png" width="30%" alt="MeoMeo ngồi bàn phím"/>
  <img src="docs/screenshots/desk_typing.png" width="30%" alt="MeoMeo gõ phím 2 tay"/>
  <img src="docs/screenshots/desk_music_black.png" width="30%" alt="MeoMeo đeo tai nghe nghe nhạc"/>
</p>
<p align="center">
  <img src="docs/screenshots/desk_hunting.png" width="23%" alt="MeoMeo chế độ săn mồi"/>
  <img src="docs/screenshots/desk_orange.png" width="23%" alt="MeoMeo skin cam"/>
  <img src="docs/screenshots/roam_walk_0.png" width="22%" alt="MeoMeo đi dạo"/>
  <img src="docs/screenshots/roam_sleep.png" width="22%" alt="MeoMeo ngủ cuộn tròn"/>
</p>

## Tính năng

- **Gõ phím 2 tay theo thời gian thực** — đọc mã phần cứng qua Windows Raw Input (`RIDEV_INPUTSINK`) để mèo đập cả 2 chân lên bàn phím cơ RGB nằm ngang, hoạt động ổn định cả khi đang chơi game toàn màn hình.
- **Hiện keycap & tổ hợp phím đầy đủ** — hiển thị nhãn phím lẻ và tổ hợp phím (`ALT+TAB`, `CTRL+SHIFT+S`, `WIN+D`, `WIN+R`, v.v.) kèm chặn lặp phím và chống kẹt modifier.
- **Mắt nhìn theo chuột & săn mồi theo bên** — đồng tử mèo liếc mượt theo con trỏ chuột; lắc chuột nhanh để mèo nghiêng người về phía con trỏ với đôi mắt tròn long lanh.
- **Đeo tai nghe LED, đèn RGB & đồng bộ nhạc hệ thống** — sau 10 giây nghỉ tay (hoặc bật/tắt ngay trong menu), mèo đeo tai nghe chụp tai có LED và lắc lư theo nhịp ~110 BPM kèm nốt nhạc bay lên, thoát ngay khi gõ phím, click chuột hoặc săn mồi. Có thể bật *Đồng bộ nhạc hệ thống* (Core Audio COM) để mèo tự phản ứng khi máy phát âm thanh, hoặc chỉnh *Hành vi khi rảnh* và *Hiệu ứng đèn phím RGB*.
- **Tự động đi dạo & chế độ dọc Taskbar** — sau `N` phút không thao tác (mặc định 3 phút; chỉnh được 1/3/5/10/Không bao giờ), mèo nhảy khỏi bàn phím để đi dạo, ngồi, nằm cuộn bánh mì, liếm lông và cuộn tròn ngủ với bóng `Zzz`. Chọn *Vùng đi dạo* giữa *Toàn màn hình* hoặc *Dọc thanh Taskbar*; click vào mèo ở bàn phím hay khi đi dạo để hiện tim, hoặc nắm kéo tự do (tự động giữ mèo trong vùng màn hình khi đổi độ phân giải/tháo màn hình phụ).
- **Tự chạy về khi bạn quay lại** — bấm phím bất kỳ hoặc click chuột thì mèo chạy về nhảy lên ghế ngay (chỉ di chuột nhẹ sẽ không làm phiền mèo).
- **7 bộ lông có sẵn, phụ kiện ghép lớp & Skin tùy chỉnh** — Mèo đen, Cam, Trắng, Mướp xám, Tuxedo, Xiêm và Tam thể; đeo *Kính ngầu*, *Mũ len*, *Nơ xinh*, đặt *Ly cà phê* hoặc *Chậu cây nhỏ* trên bàn, hoặc thêm bảng màu `.toml` vào `%APPDATA%\MeoMeo\skins\`.
- **Quyền riêng tư, chơi game & tập trung** — *Tự ẩn khi toàn màn hình* khi chơi game/xem phim, chỉnh *Độ mờ* (50%–100%), tắt/bật *Hiện phím bấm* khi chia sẻ màn hình, *Hiện tốc độ gõ (KPM)*, *Pomodoro (25/5)* kèm thông báo khay hệ thống, và *Đưa mèo về góc mặc định*.
- **Click xuyên qua & điều khiển khay hệ thống** — vùng trong suốt tự động click xuyên; bật/tắt **Click xuyên hoàn toàn** bằng `Ctrl + Alt + Shift + M` hoặc mở lại file `.exe`.
- **Tự động cập nhật an toàn** — kiểm tra GitHub Releases, xem trước tóm tắt thay đổi và đối chiếu mã kiểm tra SHA-256 trước khi cài.

## Tải về và sử dụng (Windows x64)

1. Tải file `MeoMeo-Windows-x64.exe` tại trang [Latest Release](https://github.com/minhnguyenndtm/meomeo/releases/latest).
2. Nháy đúp để chạy ngay (1 file duy nhất, không cần cài đặt).

> **Lưu ý Windows SmartScreen:** Vì file `.exe` chưa mua chứng chỉ ký số thương mại, Windows SmartScreen có thể hiện cảnh báo *"Windows protected your PC"*. Bạn chỉ cần bấm **More info → Run anyway**.
>
> **Lưu ý phần mềm diệt virus:** Do MeoMeo đọc sự kiện bàn phím/chuột toàn cục bằng Raw Input để mèo phản ứng khi bạn ở ứng dụng khác hoặc trong game, một số phần mềm diệt virus có thể báo nhầm (false positive).

## Hướng dẫn sử dụng

- **Chuột phải vào mèo**, bấm vào **biểu tượng khay hệ thống**, hoặc nhấn `Ctrl + Alt + Shift + M` để mở menu:
  - *Cho mèo đi dạo* / *Gọi mèo về bàn phím*
  - *Đeo tai nghe ngay* / *Tháo tai nghe*
  - *Đồng bộ nhạc hệ thống*
  - *Bắt đầu Pomodoro (25/5)* / *Dừng Pomodoro*
  - *Kích thước* (60% – 150%) & *Độ mờ* (50% – 100%)
  - *Thời gian rảnh đi dạo* (1 / 3 / 5 / 10 phút / Không bao giờ), *Hành vi khi rảnh*, & *Vùng đi dạo* (*Toàn màn hình* / *Dọc thanh Taskbar*)
  - *Bộ lông (Skin)* (7 mẫu có sẵn + *Skin tùy chỉnh* trong `%APPDATA%\MeoMeo\skins\`)
  - *Phụ kiện đầu* (*Kính ngầu* / *Mũ len* / *Nơ xinh*) & *Đồ trên bàn* (*Ly cà phê* / *Chậu cây nhỏ*)
  - *Tự ẩn khi toàn màn hình*, *Hiện phím bấm*, *Hiện tốc độ gõ (KPM)*, *Hiệu ứng đèn phím RGB*, & *Đưa mèo về góc mặc định*
  - *Ngôn ngữ* (Tiếng Việt / English)
  - *Click xuyên hoàn toàn* (`Ctrl + Alt + Shift + M`), *Khởi động cùng Windows*, *Kiểm tra cập nhật*
- **Giữ chuột trái và kéo** để đặt mèo ở bất kỳ vị trí nào trên màn hình.
- Khi đang bật *Click xuyên hoàn toàn*, có thể thoát bằng `Ctrl + Alt + Shift + M`, qua icon khay hệ thống, hoặc nháy đúp lại `MeoMeo-Windows-x64.exe`.

## Quyền riêng tư

Mọi tín hiệu phím và chuột chỉ được xử lý **trực tiếp trong bộ nhớ** theo thời gian thực. Ứng dụng không lưu nhật ký phím, không ghi dữ liệu phím/chuột ra đĩa (kể cả trong file chẩn đoán lỗi `%APPDATA%\MeoMeo\crash.log`) và không gửi dữ liệu gõ phím ra ngoài. Kết nối mạng duy nhất là kiểm tra bản cập nhật mới từ GitHub Releases.

## Tự biên dịch từ mã nguồn

Yêu cầu đã cài Rust (`stable` toolchain):

```powershell
cargo build --release -p meomeo-win
```

File thực thi sau khi build nằm tại `target\release\meomeo.exe`.

## Ghi công & Giấy phép

- Ý tưởng thiết kế và tham số khung bàn phím tham khảo từ [KuroCat](https://github.com/chanke17/KuroCat) (MIT License).
- Ý tưởng hành vi đi dạo trên desktop lấy cảm hứng từ [Catppuccino](https://github.com/DongH-Chen/Catppuccino) (không sử dụng mã nguồn hay hình ảnh từ Catppuccino).
- Bộ sprite pixel art được tạo mới riêng cho MeoMeo.

Phát hành theo [Giấy phép MIT](LICENSE).
