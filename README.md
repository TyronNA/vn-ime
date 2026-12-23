# VnIme

**Bộ gõ tiếng Việt Telex cho macOS — engine Rust, không gạch chân, gõ đúng cả trong Chrome.**

[![CI](https://github.com/TyronNA/vn-ime/actions/workflows/ci.yml/badge.svg)](https://github.com/TyronNA/vn-ime/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/TyronNA/vn-ime?include_prereleases)](https://github.com/TyronNA/vn-ime/releases)
![macOS 13+](https://img.shields.io/badge/macOS-13%2B-111111?logo=apple)
![Windows](https://img.shields.io/badge/Windows-x64%20th%E1%BB%AD%20nghi%E1%BB%87m-0078D4)
![Rust](https://img.shields.io/badge/Rust-2024-dea584?logo=rust)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

*A Telex Vietnamese input method for macOS: a dependency-free Rust engine behind a small InputMethodKit
app. It writes straight into the document (no marked-text underline), keeps English words intact and
handles Chrome's omnibox. MIT licensed.*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/card-hero-dark.png">
  <img src="docs/images/card-hero-light.png" alt="Gõ n g u o i w f, màn hình hiện lần lượt n, ng, ngu, nguo, nguoi, ngươi, người. Tiếng Anh giữ nguyên: user, github; ressearch thành research; SDDT thành SĐT. Khoảng 1.000 dòng code, 0 dependency, ⌘⇧ đổi Việt / Anh, giấy phép MIT.">
</picture>

<p align="center"><img src="docs/images/typing.gif" width="720" alt="Gõ thử: Tooi ddang gox tieengs Vieetj treen macOS, github vaanx giuwx nguyeen. thành Tôi đang gõ tiếng Việt trên macOS, github vẫn giữ nguyên."></p>

## Có gì

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/card-features-dark.png">
  <img src="docs/images/card-features-light.png" alt="Gõ dấu tự do và kiểu mới (hoà, khoẻ, thuỷ); tiếng Anh tự giữ nguyên; không gạch chân; chạy đúng trong Chrome, Slack, terminal; viết tắt SĐT, đc; đổi Việt / Anh bằng ⌘⇧ với chữ V / E trên menu bar.">
</picture>

## Cài đặt

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/card-install-dark.png">
  <img src="docs/images/card-install-light.png" alt="Bốn bước: tải zip ở Releases hoặc ./build.sh install; chép VnIme.app vào ~/Library/Input Methods; System Settings → Keyboard → Input Sources → + → Vietnamese → VnIme Telex; chọn VnIme trên menu bar và gõ, ⌘⇧ để đổi Việt / Anh.">
</picture>

**Bản tải sẵn** (Apple silicon, [Releases](https://github.com/TyronNA/vn-ime/releases)):

```bash
unzip VnIme-*.zip
mkdir -p ~/Library/Input\ Methods && mv VnIme.app ~/Library/Input\ Methods/
xattr -dr com.apple.quarantine ~/Library/Input\ Methods/VnIme.app   # bản build chưa notarize
```

**Tự build** (cần Rust và Xcode Command Line Tools):

```bash
git clone https://github.com/TyronNA/vn-ime && cd vn-ime
./build.sh install          # build/VnIme.app → ~/Library/Input Methods + LaunchAgent chọn lại VnIme lúc đăng nhập
```

Rồi vào **System Settings → Keyboard → Input Sources → Edit… → +**, chọn **Vietnamese → VnIme Telex**.
Chưa thấy trong danh sách thì đăng xuất rồi đăng nhập lại.

### Windows 10/11 (thử nghiệm)

Một file `VnIme.exe`, không cài đặt, không cần quyền admin. **Mới chỉ thử trên máy ảo CI, chưa có ai dùng trên máy thật.**
Tự build: `cd windows && cargo build --release` → `target\release\VnIme.exe`.

- Chữ **V** / **E** ở khay hệ thống: click trái để đổi, click phải mở menu (mở cùng Windows, thoát). **Ctrl+Shift** nhấn rồi thả cũng đổi.
- Tắt bộ gõ tiếng Việt khác (UniKey, EVKey, bàn phím Vietnamese của Windows), không thì mỗi phím bị xử lý hai lần.
- File chưa ký nên SmartScreen sẽ cảnh báo. Cửa sổ chạy bằng quyền admin không gõ được, trừ khi VnIme cũng chạy admin.
- Ô mật khẩu của Windows được bỏ qua, nhưng ô mật khẩu trong trình duyệt thì không nhận ra: chuyển sang **E** trước khi gõ.

## Bảng Telex

| Gõ | Ra | | Gõ | Ra |
|---|---|---|---|---|
| `aa` `ee` `oo` | â ê ô | | `s` | sắc  á |
| `aw` `ow` `uw` | ă ơ ư | | `f` | huyền  à |
| `w` (đứng riêng) | ư | | `r` | hỏi  ả |
| `uow` / `uwow` | ươ | | `x` | ngã  ã |
| `dd` | đ | | `j` | nặng  ạ |
| gõ lặp: `ass`, `ww`, `ddd` | as, w, dd | | `z` | bỏ dấu |

Dấu gõ ở đâu trong từ cũng được (`nguoiwf` = `nguwowif` = người). Vị trí dấu theo kiểu mới: hoà, khoẻ, thuỷ.

## Dùng hằng ngày

- **⌘⇧** nhấn rồi thả (không kèm phím nào khác) để đổi Việt ↔ Anh, có tiếng *Tink* / *Pop*. Giữ ⌘ và gõ ⇧ nhiều lần thì đổi mỗi lần gõ.
- Menu bar: **V** đỏ = Việt, **E** = Anh, **A** xám = đang dùng bàn phím khác. Click trái để đổi, click phải mở menu
  (về ABC, khởi động lại, thoát, **Ai đang khoá bộ gõ?**).
- Bỗng dưng gõ không ra dấu, chữ thành **A** xám dù chưa đổi bàn phím: có app đang bật Secure Input (hay gặp:
  Chrome khi ô mật khẩu còn focus lúc chuyển cửa sổ), macOS ép ABC toàn máy. Chuột phải → **Ai đang khoá bộ gõ?**
  chỉ ra app đó; vào app click ra khỏi ô mật khẩu hoặc ⌘Q nó.
- Gõ trên **TikTok** bị nát chữ (`tieengs` → `tieng ếngê`): chuột phải → **Gõ đúng trên TikTok…** rồi cho phép VnIme
  hỏi trình duyệt (Chrome; Edge, Brave, Vivaldi chưa thử) địa chỉ tab đang mở. Ô của TikTok không nhận kiểu ghi thẳng,
  nên ở đó VnIme gõ bằng marked text (có gạch chân).
- Chế độ Việt / Anh dùng chung cho mọi app và mọi cửa sổ.
- Từ không phải tiếng Việt thì trả lại đúng phím đã gõ. Khi bỏ dấu bằng cách gõ lặp mà nuốt mất chữ đôi thật
  (`session`, `error`), VnIme hỏi từ điển tiếng Anh của macOS để giữ lại.

## Bên trong

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/card-how-dark.png">
  <img src="docs/images/card-how-light.png" alt="Phím Telex vào engine Rust, engine tách phụ âm đầu, vần, âm cuối và trả lại phím gốc khi sai vần. Phần Swift dùng InputMethodKit chỉ viết lại phần đuôi vừa đổi và đọc lại văn bản để chắc đúng chỗ. App thường: ghi thẳng, không gạch chân. Terminal: marked text. Không có code mạng, không ghi file.">
</picture>

| File | Vai trò |
|---|---|
| `src/lib.rs` | Engine Telex (Rust, không dependency) + C ABI `ime_*` + test |
| `macos/Controller.swift` | `IMKInputController`: nhận phím, ghi thẳng vào văn bản hoặc marked text, ⌘⇧ |
| `macos/Browser.swift` | Hỏi trình duyệt địa chỉ tab đang mở (nhận ra TikTok) |
| `macos/Mode.swift` | Chữ V / E / A trên menu bar và menu chuột phải |
| `windows/` | Bản Windows (crate riêng): hook bàn phím + khay hệ thống, `typist.rs` quyết định phím nào sửa chữ |
| `examples/typing.rs` | In ra màn hình sau từng phím; nguồn của GIF phía trên |
| `docs/cards/` | Vẽ các card (`build.js`, cần Chrome) và GIF (`typing_gif.py`, cần Pillow) |

**Vì sao không dùng marked text như các bộ gõ khác?** Từ macOS 26, hệ thống thay kiểu hiển thị marked text
của bộ gõ bằng gạch chân màu nhấn của riêng nó. VnIme ghi thẳng chữ vào văn bản và dùng
`insertText(_:replacementRange:)` để viết lại phần vừa đổi. App nào không nhận vị trí thay thế (lệch hai lần liền)
thì tự quay về marked text. Terminal luôn dùng marked text; TikTok cũng vậy khi đã bật **Gõ đúng trên TikTok…**.

Engine không sửa chữ tại chỗ: sau mỗi phím nó tính lại cả từ từ các phím gốc. Nhờ vậy xoá lùi chỉ là bỏ phím
cuối, và trạng thái không bao giờ lệch so với màn hình.

## Riêng tư

Bộ gõ thấy mọi phím bạn gõ. VnIme không có code mạng, không ghi file, không log. Nó chỉ giữ các phím của
**từ đang gõ**, gõ xong từ là xoá. Quyền Automation với trình duyệt là tuỳ
chọn: khi bật, lúc vào ô và đầu mỗi từ VnIme hỏi địa chỉ tab đang mở để nhận ra TikTok, so xong là bỏ. Code đủ ngắn
(~1.000 dòng) để bạn tự đọc hết.

## Đóng góp

Bug và PR đều được chào đón: xem [CONTRIBUTING.md](CONTRIBUTING.md). Báo lỗi bảo mật thì gửi riêng, xem
[SECURITY.md](SECURITY.md).

Luật vần (nguyên âm nào đi được với âm cuối nào) dựa theo [bamboo-core](https://github.com/BambooEngine/bamboo-core)
(MIT), engine của ibus-bamboo.

## Ủng hộ

Nếu VnIme giúp bạn gõ sướng tay hơn, một ⭐ là đủ vui. Muốn mời cà phê:

**USDT trên TRON (TRC20):** `TPUmiba6BHzfLQ8HNnyS8H4jjNksmDNg6J`

> Chỉ gửi USDT, và chỉ qua mạng TRON (TRC20). Gửi thứ khác vào địa chỉ này sẽ mất.

## Giấy phép

[MIT](LICENSE).
