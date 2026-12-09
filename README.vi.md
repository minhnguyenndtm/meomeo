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

- **Gõ phím 2 tay theo thời gian thực & Turbo Flow** — đọc mã phần cứng qua Windows Raw Input (`RIDEV_INPUTSINK`) để mèo đập cả 2 chân lên bàn phím cơ RGB nằm ngang (xoay chuẩn 180° theo góc nhìn của mèo), hoạt động ổn định cả khi đang chơi game toàn màn hình. Khi giữ tốc độ gõ cao liên tục (ngưỡng `100–500 KPM`, mặc định `200`), mèo bật trạng thái *Turbo Typing* với mắt tập trung, tia lửa động và tăng tốc dải RGB.
- **Hiện keycap & tổ hợp phím đầy đủ** — hiển thị nhãn phím lẻ và tổ hợp phím (`ALT+TAB`, `CTRL+SHIFT+S`, `WIN+D`, `WIN+R`, v.v.) kèm chặn lặp phím và chống kẹt modifier.
- **Mắt nhìn theo chuột, Vuốt ve (Petting) & Săn mồi theo bên** — đồng tử mèo liếc mượt theo con trỏ chuột; vuốt nhẹ lên đầu mèo để hiện mắt cười `^ ^`, má hồng kèm tiếng gừ nhẹ tùy chọn; lắc chuột nhanh để mèo nghiêng người về phía con trỏ với đôi mắt tròn long lanh.
- **Smart Audio Sync & Tai nghe LED bám nhịp** — sau 10 giây nghỉ tay (hoặc bật/tắt ngay trong menu), mèo đeo tai nghe có LED và lắc lư theo nhạc kèm nốt nhạc bay lên. Chọn chế độ *Đồng bộ âm thanh* (*Tắt* / *Chỉ Media* qua Windows SMTC + Core Audio / *Mọi âm thanh* qua Core Audio peak) và *Độ nhạy nhịp* (*Thấp* / *Vừa* / *Cao*) để đầu mèo, LED tai nghe và dải RGB bàn phím phản ứng theo nhịp beat.
- **Living Pet: Đậu mép cửa sổ & Đèn Laser** — sau `N` phút không thao tác (mặc định 3 phút; chỉnh được 1/3/5/10/Không bao giờ), mèo nhảy khỏi bàn phím để đi dạo, ngồi, nằm cuộn bánh mì, liếm lông và cuộn tròn ngủ với bóng `Zzz`. Bật *Đậu lên cửa sổ* để mèo tự nhảy lên cạnh trên các cửa sổ đang mở, chọn *Vùng đi dạo* (*Toàn màn hình* / *Dọc thanh Taskbar*), hoặc bật chế độ *Đèn Laser* (bấm `Esc` để tắt) để mèo chạy đuổi và vồ đốm laser theo trỏ chuột.
- **Pomodoro Focus nâng cao** — 3 preset (`25/5/15`, `50/10/20`, `15/3/10`) cùng tùy chỉnh thời gian riêng, *Tạm dừng / Tiếp tục*, *Chuyển pha*, *Nghỉ dài*, tự động lặp, thống kê & chuỗi ngày (*Streak*) trong ngày, thanh HUD 4 màu trạng thái và âm báo WAV tổng hợp trực tiếp trong RAM.
- **7 bộ lông có sẵn, phụ kiện cả Desk & Roam, Skin tùy chỉnh** — Mèo đen, Cam, Trắng, Mướp xám, Tuxedo, Xiêm và Tam thể; đeo *Kính ngầu*, *Mũ len*, *Nơ xinh* (hỗ trợ cả ở chế độ Desk lẫn khi đi dạo Roam), đặt *Ly cà phê* hoặc *Chậu cây nhỏ* trên bàn, hoặc tạo/chỉnh bảng màu `.toml` trong `%APPDATA%\MeoMeo\skins\`.
- **Cửa sổ Cài đặt native 4 tab & bảo vệ riêng tư** — Cửa sổ *Cài đặt...* chuẩn DPI (*Chung*, *Giao diện*, *Âm thanh*, *Pomodoro*), *Tự ẩn khi toàn màn hình*, *Độ mờ* (50%–100%), *Hiện phím bấm*, *Hiện tốc độ gõ (KPM)* và *Đưa mèo về góc mặc định*.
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
  - *Cài đặt...* (cửa sổ cấu hình 4 tab: Chung, Giao diện, Âm thanh, Pomodoro)
  - *Cho mèo đi dạo* / *Gọi mèo về bàn phím*
  - *Chế độ Laser* (bấm `Esc` để tắt)
  - *Đeo tai nghe ngay* / *Tháo tai nghe*
  - *Đồng bộ âm thanh* (*Tắt* / *Chỉ Media* / *Mọi âm thanh*) & *Độ nhạy nhịp* (*Thấp* / *Vừa* / *Cao*)
  - *Pomodoro* (*25/5/15*, *50/10/20*, *15/3/10*, *Tạm dừng / Tiếp tục*, *Chuyển pha*, *Dừng*)
  - *Kích thước* (60% – 150%) & *Độ mờ* (50% – 100%)
  - *Bộ lông (Skin)* (7 mẫu có sẵn + *Skin tùy chỉnh* & *Mở thư mục skins* trong `%APPDATA%\MeoMeo\skins\`)
  - *Phụ kiện đầu* (*Kính ngầu* / *Mũ len* / *Nơ xinh*) & *Đồ trên bàn* (*Ly cà phê* / *Chậu cây nhỏ*)
  - *Ngôn ngữ* (Tiếng Việt / English)
  - *Click xuyên hoàn toàn* (`Ctrl + Alt + Shift + M`), *Khởi động cùng Windows*, *Kiểm tra cập nhật*
- **Giữ chuột trái và kéo** để đặt mèo ở bất kỳ vị trí nào trên màn hình.
- Khi đang bật *Click xuyên hoàn toàn*, có thể thoát bằng `Ctrl + Alt + Shift + M`, qua icon khay hệ thống, hoặc nháy đúp lại `MeoMeo-Windows-x64.exe`.

## Quyền riêng tư

Mọi tín hiệu phím và chuột chỉ được xử lý **trực tiếp trong bộ nhớ** theo thời gian thực. Ứng dụng không lưu nhật ký phím, không ghi dữ liệu phím/chuột ra đĩa (kể cả trong file chẩn đoán lỗi `%APPDATA%\MeoMeo\crash.log`) và không gửi dữ liệu gõ phím ra ngoài. Chế độ đồng bộ âm thanh *Chỉ Media* chỉ đọc trạng thái `PlaybackStatus` từ Windows SMTC (tuyệt đối không đọc tên bài hát, nghệ sĩ hay ứng dụng phát), và tính năng *Đậu lên cửa sổ* chỉ đọc tọa độ hình học DWM của cửa sổ hiển thị (tuyệt đối không đọc tiêu đề cửa sổ hay tên tiến trình). Kết nối mạng duy nhất là kiểm tra bản cập nhật mới từ GitHub Releases.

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
