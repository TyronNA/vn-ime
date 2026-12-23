# Đóng góp cho VnIme

Cảm ơn bạn ghé qua. Bug report, ca gõ sai và PR nhỏ gọn đều rất quý.

| Bạn muốn… | Làm thế này |
|---|---|
| 🐞 Báo gõ sai | Mở [bug report](https://github.com/TyronNA/vn-ime/issues/new?template=bug_report.md): **phím đã gõ**, chữ ra, chữ mong muốn, app nào |
| 💡 Đề xuất tính năng | Mở [feature request](https://github.com/TyronNA/vn-ime/issues/new?template=feature_request.md) trước khi viết code |
| 🔒 Báo lỗi bảo mật | **Đừng** mở issue: xem [SECURITY.md](SECURITY.md) |
| 🛠️ Gửi sửa lỗi | Fork → branch → PR, kèm test |

## Build và test

```bash
cargo test                      # engine: các ca Telex trong src/lib.rs
./build.sh                      # build/VnIme.app (cần Xcode Command Line Tools)
(cd windows && cargo test)      # phần xử lý phím của bản Windows, chạy được trên Mac
./build.sh install              # chép vào ~/Library/Input Methods và tắt bản cũ đang chạy
cargo run --example typing -- "Tieengs Vieetj"   # xem màn hình sau từng phím
```

Không có Apple Developer certificate thì `build.sh` tự ký ad-hoc. Đặt `VNIME_SIGN=<SHA-1>` để ký bằng
identity của bạn.

## Ca gõ sai = một dòng test

Hầu hết lỗi engine sửa xong chỉ cần thêm một cặp `("phím", "chữ ra")` vào `words()` hoặc
`undo_and_english()` trong `src/lib.rs`. PR sửa engine **phải** có ca đó. Nếu chữ hiện sai *trong lúc gõ*
(nhảy về phím gốc rồi quay lại), thêm vào `no_jump_while_typing()`.

Lỗi chỉ xảy ra ở một app (Chrome, Slack, terminal…) nằm ở `macos/Controller.swift`, không có test tự động:
ghi rõ app, phiên bản macOS, và đã thử những gì.

## Những chỗ dễ vấp

- **Không dùng marked text cho app thường.** macOS 26 tự gạch chân nó; VnIme ghi thẳng rồi viết lại phần đuôi.
- **Phím xoá của app luôn chạy** (Chromium chạy cả sau khi đã thay chữ), nên khi xoá lùi VnIme ghi thêm một
  chữ dư cho nó xoá.
- **Chromium trả vị trí con trỏ từ cache, chậm một hai phím.** `locate()` đọc lại văn bản trước khi tin.
- **Đừng hỏi trình duyệt (Apple Event) trong `handle()`.** Nó đang chờ bộ gõ xử lý phím nên không trả lời, mỗi từ
  khựng tới hết giờ. `refreshTikTok()` hỏi ở nền, từ sau mới dùng kết quả.
- **Phím tắt có ⌘ / ⌃ / ⌥ chốt từ trước**, kể cả khi modifier vừa nhấn xuống (Chrome bắt ⌘L / ⌘T trước bộ gõ).
- Comment giải thích *vì sao* — đọc chúng (và `git log -p`) trước khi "dọn" code trông lạ.

## Phong cách

- Code gọn, theo đúng file đang sửa. Comment chỉ ghi điều không hiển nhiên.
- Commit subject: câu tiếng Anh viết hoa đầu, không prefix, ví dụ `Keep the tone when a word is retyped`.

Đóng góp được cấp phép theo [MIT](LICENSE), như phần còn lại của dự án.
