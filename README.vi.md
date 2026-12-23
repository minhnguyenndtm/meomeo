# MeoMeo

[English](README.md) · **Tiếng Việt**

Chú mèo pixel native siêu nhẹ cho Windows (~2.1 MB): ngồi sau bàn phím cơ RGB nằm ngang gõ bằng cả 2 tay theo thao tác thật của bạn khi làm việc hoặc chơi game — đeo tai nghe lắc lư nghe nhạc khi bạn nghỉ tay, và tự nhảy xuống đi dạo, nằm ngủ trên màn hình.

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
<p align="center">
  <img src="docs/screenshots/desk_theme_pastel.png" width="23%" alt="MeoMeo bàn phím Pastel"/>
  <img src="docs/screenshots/desk_flipped.png" width="23%" alt="MeoMeo lật ngang Desk"/>
  <img src="docs/screenshots/desk_crown.png" width="23%" alt="MeoMeo vương miện và đèn bàn"/>
  <img src="docs/screenshots/desk_nudge.png" width="23%" alt="MeoMeo nhắc nghỉ mắt uống nước"/>
</p>
<p align="center">
  <img src="docs/screenshots/settings_general.png" width="48%" alt="Cửa sổ Cài đặt Neo-Brutalist 3 cột — Tab Chung"/>
  <img src="docs/screenshots/settings_pomodoro.png" width="48%" alt="Cửa sổ Cài đặt Neo-Brutalist 3 cột — Tab Pomodoro & biểu đồ 7 ngày"/>
</p>

## Tính năng

- **Gõ phím 2 tay theo thời gian thực, Sprite Atlas v2 & Turbo Flow** — đọc mã phần cứng qua Windows Raw Input (`RIDEV_INPUTSINK`) cùng bộ Sprite Atlas v2 sắc nét (`150×120` Desk có pha chuyển tay trung gian `Mid` & chớp mắt `HalfBlink`, và `84×96` Roam đủ 24 frame) để mèo đập cả 2 chân lên bàn phím cơ RGB nằm ngang (xoay chuẩn 180° theo góc nhìn của mèo), hoạt động ổn định cả khi đang chơi game toàn màn hình. Khi giữ tốc độ gõ cao liên tục (ngưỡng `100–500 KPM`, mặc định `200`), mèo bật trạng thái *Turbo Typing* với mắt tập trung, tia lửa động và tăng tốc dải RGB.
- **Hiện keycap & tổ hợp phím đầy đủ** — hiển thị nhãn phím lẻ và tổ hợp phím (`ALT+TAB`, `CTRL+SHIFT+S`, `WIN+D`, `WIN+R`, v.v.) kèm chặn lặp phím và chống kẹt modifier.
- **Mắt nhìn theo chuột, Vuốt ve (Petting) & Săn mồi theo bên** — đồng tử mèo liếc mượt theo con trỏ chuột; vuốt nhẹ lên đầu mèo để hiện mắt cười `^ ^`, má hồng kèm tiếng gừ nhẹ tùy chọn; lắc chuột nhanh để mèo nghiêng người về phía con trỏ với đôi mắt tròn long lanh.
- **Smart Audio Sync & Tai nghe LED bám nhịp** — sau 10 giây nghỉ tay (hoặc bật/tắt ngay trong menu), mèo đeo tai nghe có LED và lắc lư theo nhạc kèm nốt nhạc bay lên. Chọn chế độ *Đồng bộ âm thanh* (*Tắt* / *Chỉ Media* qua Windows SMTC + Core Audio / *Mọi âm thanh* qua Core Audio peak) và *Độ nhạy nhịp* (*Thấp* / *Vừa* / *Cao*) để đầu mèo, LED tai nghe và dải RGB bàn phím phản ứng theo nhịp beat.
- **Living Pet: Đậu mép cửa sổ & Đèn Laser** — sau `N` phút không thao tác (mặc định 3 phút; chỉnh được 1/3/5/10/Không bao giờ), mèo nhảy khỏi bàn phím để đi dạo, ngồi, nằm cuộn bánh mì, liếm lông và cuộn tròn ngủ với bóng `Zzz`. Bật *Đậu lên cửa sổ* để mèo tự nhảy lên cạnh trên các cửa sổ đang mở, chọn *Vùng đi dạo* (*Toàn màn hình* / *Dọc thanh Taskbar*), hoặc bật chế độ *Đèn Laser* (bấm `Esc` để tắt) để mèo chạy đuổi và vồ đốm laser theo trỏ chuột.
- **Pomodoro Focus nâng cao** — 3 preset (`25/5/15`, `50/10/20`, `15/3/10`) cùng tùy chỉnh thời gian riêng, nút *Bắt đầu / Tạm dừng / Tiếp tục / Bỏ qua / Dừng* ngay trong menu khay và cửa sổ Cài đặt, *Nghỉ dài*, tự động lặp, thống kê & chuỗi ngày (*Streak*) trong ngày, biểu đồ cột lịch sử 7 ngày, thanh HUD 4 màu trạng thái và âm báo WAV tổng hợp trực tiếp trong RAM.
- **Nhịp sinh học & Nhắc nghỉ nhẹ nhàng (Daily Rhythm & Gentle Nudge)** — tự điều chỉnh theo giờ địa phương (duỗi vai buổi sáng `05:00–10:59`, ngáp và buồn ngủ nhanh hơn vào ban đêm `23:00–04:59`) và nhắc uống nước/nghỉ mắt nhẹ nhàng (bong bóng `WaterDrop` + viền bàn phím cyan, ưu tiên hiển thị ngay cả khi đang nghe nhạc) khi gõ liên tục ngoài phiên Pomodoro.
- **Setup & Desk Master: Chủ đề bàn phím, LED RGB, Bảng màu & Bảng Frame ảnh** — 7 bộ lông có sẵn, 4 chủ đề bàn phím (*Tối*, *Cổ điển*, *Pastel*, *Đơn sắc*), 5 chế độ LED RGB (*Tắt*, *Cầu vồng*, *Nhịp thở*, *Chớp theo phím*, *Màu tĩnh*), *Lật ngang Desk (180°)*, phụ kiện đầu (*Kính ngầu*, *Mũ len*, *Nơ xinh*, *Vương miện mini* ở cả Desk & Roam), đồ trên bàn (*Ly cà phê*, *Chậu cây nhỏ*, *Đèn bàn nhỏ*, *Xương rồng pixel*), trình chỉnh bảng màu 7 màu `.toml` trực tiếp trong `skins\`, và **Bảng Frame ảnh tùy chỉnh (Custom Frame Packs)** (`5×3` / mượt `5×4` Desk + `6×4` Roam) hỗ trợ giữ nguồn HiDPI `2×`/`4×`, lọc viền mờ ghost-alpha, báo lỗi nhập PNG chi tiết VI/EN, đổi tên/nhân bản nguyên tử và công cụ CLI hậu xử lý tùy chọn (`scripts/process_frame_pack.py`).
- **Cửa sổ Cài đặt Neo-Brutalist 3 cột, Phím tắt toàn cục & Portable** — Cửa sổ *Cài đặt...* Win32 native hỗ trợ Per-Monitor DPI động (`WM_DPICHANGED`, tự kẹp theo màn hình), 5 tab (*Chung*, *Ngoại hình* gồm 2 tab con *Skin & Giao diện* / *Bảng Frame ảnh*, *Âm thanh*, *Pomodoro*, *Phím tắt*) cùng cột xem trước trực tiếp *Hồ sơ mèo (Cat Spec Sheet)* có nút đổi tư thế xem trước trực tiếp (*Live Pose Preview*); tích hợp nút *Kiểm tra cập nhật* & điều khiển Pomodoro, 4 phím tắt toàn cục tùy chỉnh kèm cảnh báo & hoàn tác khi xung đột, ghi nhớ vị trí Desk theo từng cấu hình màn hình (`WM_DISPLAYCHANGE`), tự giảm nhịp khi bật Windows Battery Saver, *Tự ẩn khi toàn màn hình*, *Độ mờ* (40%–100%), *Hiện phím bấm*, *Hiện tốc độ gõ (KPM)*, *Tắt tất cả âm thanh* và chế độ Portable (`--portable` hoặc `meomeo.portable`).
- **Click xuyên qua, Lưu cấu hình an toàn & Tự động cập nhật** — vùng trong suốt tự động click xuyên; bật/tắt **Click xuyên hoàn toàn** bằng `Ctrl + Alt + Shift + M` hoặc mở lại file `.exe`. Lưu `config.toml` nguyên tử kèm tự động khôi phục từ `config.toml.bak` khi lỗi, và tự kiểm tra cập nhật GitHub Releases (trì hoãn 15s sau khi mở hoặc kiểm tra thủ công từ tray/Cài đặt) kèm đối chiếu SHA-256.

## Tải về và sử dụng (Windows x64)

1. Tải file `MeoMeo-Windows-x64.exe` (1 file duy nhất) hoặc `MeoMeo-Windows-x64-Portable.zip` (đóng gói sẵn `meomeo.portable`) tại trang [Latest Release](https://github.com/minhnguyenndtm/meomeo/releases/latest).
2. Nháy đúp để chạy ngay (nằm gọn trong khay hệ thống). Manifest mẫu cho Scoop và Winget có sẵn trong thư mục `packaging/`.

> **Lưu ý Windows SmartScreen:** Vì file `.exe` chưa mua chứng chỉ ký số thương mại, Windows SmartScreen có thể hiện cảnh báo *"Windows protected your PC"*. Bạn chỉ cần bấm **More info → Run anyway**.
>
> **Lưu ý phần mềm diệt virus:** Do MeoMeo đọc sự kiện bàn phím/chuột toàn cục bằng Raw Input để mèo phản ứng khi bạn ở ứng dụng khác hoặc trong game, một số phần mềm diệt virus có thể báo nhầm (false positive).

## Hướng dẫn sử dụng

- **Chuột phải vào mèo**, bấm vào **biểu tượng khay hệ thống**, hoặc nhấn `Ctrl + Alt + Shift + M` để bật/tắt Click xuyên và mở menu:
  - *Cho mèo đi dạo* / *Gọi mèo về bàn phím*
  - *Đeo tai nghe ngay* / *Tháo tai nghe*
  - *Chế độ Laser* (bấm `Esc` để tắt)
  - *Đồng bộ âm thanh* (*Tắt* / *Chỉ Media* / *Mọi âm thanh*, *Nhún theo nhịp*, *Độ nhạy bắt nhịp* *Thấp* / *Vừa* / *Cao*)
  - *Pomodoro* (*Bắt đầu / Tạm dừng / Tiếp tục*, *Bỏ qua phiên*, *Dừng*, preset `25/5/15`, `50/10/20`, `15/3/10`, *Tự lặp chu kỳ*, *Âm báo chuyển phiên*)
  - *Cài đặt...* (cửa sổ native Neo-Brutalist 3 cột kèm *Hồ sơ mèo* trực tiếp & đổi tư thế xem trước: *Chung* — Ngôn ngữ, Kích thước `60%–150%`, Độ mờ `40%–100%`, Thời gian rảnh & Vùng đi dạo, Đậu cửa sổ, Vuốt ve, Nhịp sinh học, Nhắc nghỉ, *Kiểm tra cập nhật*; *Ngoại hình* — *Skin & Giao diện* [Skin, trình chỉnh bảng màu 7 màu, Phụ kiện đầu, Đồ trên bàn, Chủ đề bàn phím, LED RGB, Lật ngang Desk, Turbo Typing] và *Bảng Frame ảnh* [nhập/quản lý sheet `5×3`/`5×4` Desk & `6×4` Roam, Đổi tên/Nhân bản, hướng dẫn prompt]; *Âm thanh* & *Tắt tất cả âm thanh*; *Pomodoro* preset/tùy chỉnh, nút *Bắt đầu/Tạm dừng/Bỏ qua/Dừng* & biểu đồ 7 ngày; *Phím tắt* kèm hoàn tác khi xung đột)
  - *Bộ lông (Skin)* (7 mẫu có sẵn + *Skin tùy chỉnh* & *Mở thư mục skins* trong `%APPDATA%\MeoMeo\skins\` hoặc `skins\` ở chế độ Portable)
  - *Phụ kiện đầu* (*Không đeo* / *Kính ngầu* / *Mũ len* / *Nơ xinh* / *Vương miện mini*)
  - *Đưa mèo về góc mặc định*, *Tắt tất cả âm thanh*, *Click xuyên hoàn toàn* (`Ctrl + Alt + Shift + M`), *Kiểm tra cập nhật*, *Thoát*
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
