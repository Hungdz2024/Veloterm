# VeloTerm

**Modern, lightweight Windows 10 & 11 Terminal Emulator built with Rust.**

[English](#english) • [Tiếng Việt](#tiếng-việt)

![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?style=flat-square&logo=windows)
![Language](https://img.shields.io/badge/built%20with-Rust-DEA584?style=flat-square&logo=rust)
![Shells](https://img.shields.io/badge/shells-PowerShell%207%20%7C%20Bash%20%7C%20CMD-4ade80?style=flat-square)
![Encoding](https://img.shields.io/badge/encoding-UTF--8%20%2F%20Vietnamese-blue?style=flat-square)

---

<a name="english"></a>
## English

**VeloTerm** is a fast, minimalist, solid-color terminal emulator written in **Rust** (ConPTY + WebView2) designed for Windows 10 and Windows 11. It launches **PowerShell 7** by default directly inside your system user folder (`%USERPROFILE%`), includes built-in **Bash**, **CMD**, and **Windows PowerShell** support, handles **Vietnamese UTF-8** cleanly, and stays ready in the background so you can summon it anytime with `Alt + T`.

### Key Features
- **PowerShell 7 Default**: Opens directly in your system user directory (`%USERPROFILE%`).
- **Multi-Shell Support**: Built-in detection and switching for **PowerShell 7 (`pwsh`)**, **Git Bash (`bash`)**, **Command Prompt (`cmd`)**, and **Windows PowerShell**.
- **Full Vietnamese UTF-8 Support**: Native UTF-8 process manifest, automatic `chcp 65001` / `$OutputEncoding` / `LANG=en_US.UTF-8`, streaming UTF-8 decoding, Unicode 11 width handling, and full IME compatibility (Unikey, EVKey, Windows Telex/VNI).
- **Clean Solid UI**: Frameless rounded window with customizable solid background color, color themes (Velvet Dark, Tokyo Night, Dracula, Catppuccin Mocha, Nord, One Dark Pro), font family, font size, line height, and cursor style.
- **Multi-Tab Workflow**: Open, switch, and close multiple terminal tabs seamlessly.
- **Instant Global Quick-Launch (`Alt + T`)**: Closing the window minimizes it to the system tray by default so pressing `Alt + T` immediately brings it back from anywhere on Windows.
- **Bilingual Settings (`Alt + .`)**: Switch UI language between **English** and **Tiếng Việt**, customize shells, shortcuts, fonts, and themes on the fly.
- **Standalone Setup Wizard (`VeloTerm-Setup.exe`)**:
  - Defaults to **English** with an instant switch to **Tiếng Việt**.
  - Scans your system for required runtimes (**WebView2 Runtime**, **PowerShell 7**, **Git Bash**, **Visual C++ Redistributable**, **Cascadia Code / JetBrains Mono**) and installs missing ones automatically via `winget`.
  - Creates Desktop & Start Menu shortcuts, adds `veloterm` to User `PATH`, registers Windows Startup (enabled by default), and registers a clean uninstaller in Windows Apps & Features.

### Keyboard Shortcuts
| Shortcut | Action |
|---|---|
| `Alt + T` | Global Quick Show / Hide (from anywhere in Windows) |
| `Alt + .` | Open / Close Settings |
| `Alt + =` / `Ctrl + =` | Increase font size |
| `Alt + -` / `Ctrl + -` | Decrease font size |
| `Alt + 0` / `Ctrl + 0` | Reset font size |
| `Ctrl + T` / `Ctrl + Shift + T` | New tab |
| `Ctrl + W` | Close current tab |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | Next / Previous tab |
| `Ctrl + 1` .. `Ctrl + 9` | Jump to tab 1–9 |
| `Ctrl + C` | Copy selection (or send `SIGINT` if nothing selected) |
| `Ctrl + V` / Right-Click | Paste from clipboard |
| `Alt + Enter` / `F11` | Toggle fullscreen |

### Installation
1. Download and run `dist/VeloTerm-Setup.exe`.
2. Let the installer check and install any missing dependencies via `winget`.
3. Choose your install folder & options, click **Install**, and click **Finish**.

### Clone & Build from Source
**Prerequisites:**
- [Git](https://git-scm.com/download/win)
- [Rust toolchain (`rustup` / `cargo`)](https://rustup.rs/) with MSVC target (`x86_64-pc-windows-msvc`)
- [Visual Studio 2022 Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (workload: **Desktop development with C++**)

**1. Clone the repository:**
```powershell
git clone https://github.com/Hungdz2024/Veloterm.git
cd Veloterm
```

**2. Build release binaries (App + Standalone Installer):**
```powershell
.\build_release.ps1
```

**Or build manually with Cargo:**
```powershell
# Run terminal in debug mode
cargo run -p veloterm

# Build release terminal only
cargo build --release -p veloterm

# Build standalone installer (embeds target\release\veloterm.exe)
cargo build --release -p veloterm-installer --features embed-app
```

Output binaries in `dist\`:
- `dist\veloterm.exe` — Portable standalone executable
- `dist\VeloTerm-Setup.exe` — Standalone installer with `veloterm.exe` embedded

### Project Structure
```text
├── Cargo.toml                  # Rust workspace configuration
├── build_release.ps1           # Release build script (app + installer)
└── crates/
    ├── veloterm/               # Main terminal emulator (ConPTY, hotkeys, tray, UI)
    └── installer/              # 4-step Setup Wizard with dependency scanner
```

---

<a name="tiếng-việt"></a>
## Tiếng Việt

**VeloTerm** là trình giả lập Terminal gọn nhẹ, viết bằng **Rust** (ConPTY + WebView2) dành cho Windows 10 và Windows 11. Ứng dụng mở mặc định **PowerShell 7** trỏ thẳng vào thư mục người dùng hệ thống (`%USERPROFILE%`), tích hợp sẵn **Bash**, **CMD**, **Windows PowerShell**, hiển thị chuẩn **Tiếng Việt UTF-8**, và chạy ngầm khi đóng để bạn gọi lên ngay lập tức bằng `Alt + T`.

### Tính năng nổi bật
- **Mặc định PowerShell 7**: Tự động trỏ thẳng vào thư mục User hệ thống (`%USERPROFILE%`).
- **Tích hợp sẵn nhiều Shell**: Hỗ trợ mở tab **PowerShell 7 (`pwsh`)**, **Git Bash (`bash`)**, **Command Prompt (`cmd`)**, và **Windows PowerShell**.
- **Hỗ trợ Tiếng Việt UTF-8 chuẩn**: Bật UTF-8 ở cấp manifest hệ thống, tự cấu hình `chcp 65001` / `$OutputEncoding` / `LANG=en_US.UTF-8`, giải mã UTF-8 theo luồng và tương thích tốt với các bộ gõ Tiếng Việt (Unikey, EVKey, Windows Telex/VNI).
- **Giao diện tối giản màu Solid**: Khung không viền bo góc gọn gàng, tùy chỉnh màu nền đơn sắc, bảng màu (Velvet Dark, Tokyo Night, Dracula, Catppuccin Mocha, Nord, One Dark Pro), phông chữ, cỡ chữ, chiều cao dòng và kiểu con trỏ.
- **Đa tab (Multi-tab)**: Tạo, chuyển đổi và đóng nhiều tab terminal nhanh chóng.
- **Chạy ngầm & Mở nhanh toàn cục (`Alt + T`)**: Khi ấn nút `×` để đóng cửa sổ, app tự ẩn xuống khay hệ thống (mặc định) để bạn chỉ cần nhấn `Alt + T` là mở lại ngay mà không cần tìm ứng dụng.
- **Cài đặt song ngữ (`Alt + .`)**: Chuyển đổi tức thì giữa **English** và **Tiếng Việt**, chỉnh shell mặc định, màu sắc, phông chữ, phím tắt...
- **Trình cài đặt độc lập (`VeloTerm-Setup.exe`)**:
  - Mặc định ngôn ngữ **English**, có hộp chọn đổi sang **Tiếng Việt** ngay trên thanh trên cùng.
  - Tự động quét thư viện hệ thống (**WebView2 Runtime**, **PowerShell 7**, **Git Bash**, **Visual C++ Redistributable**, font **Cascadia Code / JetBrains Mono**) và hỗ trợ cài bổ sung tự động qua `winget` nếu thiếu.
  - Tự tạo shortcut Desktop & Start Menu, thêm `veloterm` vào User `PATH`, mặc định bật khởi động cùng Windows và đăng ký trình gỡ cài đặt chuẩn trong Windows Settings.

### Phím tắt
| Phím tắt | Chức năng |
|---|---|
| `Alt + T` | Mở / Ẩn nhanh cửa sổ ở bất kỳ đâu trên Windows |
| `Alt + .` | Mở / Đóng Cài đặt |
| `Alt + =` / `Ctrl + =` | Phóng to cỡ chữ |
| `Alt + -` / `Ctrl + -` | Thu nhỏ cỡ chữ |
| `Alt + 0` / `Ctrl + 0` | Đặt lại cỡ chữ mặc định |
| `Ctrl + T` / `Ctrl + Shift + T` | Tạo tab mới |
| `Ctrl + W` | Đóng tab hiện tại |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | Chuyển tab tiếp theo / trước đó |
| `Ctrl + 1` .. `Ctrl + 9` | Nhảy nhanh tới tab 1–9 |
| `Ctrl + C` | Sao chép (nếu đang bôi đen) hoặc ngắt lệnh (`SIGINT`) |
| `Ctrl + V` / Chuột phải | Dán từ Clipboard |
| `Alt + Enter` / `F11` | Bật / Tắt toàn màn hình |

### Cài đặt nhanh
1. Tải và chạy `dist/VeloTerm-Setup.exe`.
2. Để trình cài đặt quét và tự cài bổ sung các thư viện còn thiếu (nếu có) qua `winget`.
3. Chọn thư mục cài đặt & tùy chọn, bấm **Cài đặt** → **Hoàn thành**.

### Clone & Tự biên dịch từ mã nguồn
**Yêu cầu:**
- [Git](https://git-scm.com/download/win)
- [Rust toolchain (`rustup` / `cargo`)](https://rustup.rs/) với target MSVC (`x86_64-pc-windows-msvc`)
- [Visual Studio 2022 Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (chọn gói **Desktop development with C++**)

**1. Clone dự án về máy:**
```powershell
git clone https://github.com/Hungdz2024/Veloterm.git
cd Veloterm
```

**2. Biên dịch bản Release (gồm cả App và Trình cài đặt độc lập):**
```powershell
.\build_release.ps1
```

**Hoặc biên dịch thủ công bằng Cargo:**
```powershell
# Chạy thử terminal ở chế độ debug
cargo run -p veloterm

# Chỉ build file veloterm.exe (release)
cargo build --release -p veloterm

# Build trình cài đặt độc lập (nhúng sẵn target\release\veloterm.exe)
cargo build --release -p veloterm-installer --features embed-app
```

File sau khi biên dịch nằm trong thư mục `dist\`:
- `dist\veloterm.exe` — Chương trình chạy trực tiếp (portable)
- `dist\VeloTerm-Setup.exe` — Trình cài đặt độc lập (đã nhúng sẵn `veloterm.exe`)
