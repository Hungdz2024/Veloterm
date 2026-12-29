use serde::Serialize;
use std::env;
use std::path::PathBuf;
use std::process::Command;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use winreg::RegKey;

#[derive(Debug, Clone, Serialize)]
pub struct DependencyStatus {
    pub id: String,
    pub name_vi: String,
    pub name_en: String,
    pub desc_vi: String,
    pub desc_en: String,
    pub required: bool,
    pub installed: bool,
    pub detail: String,
    pub winget_id: String,
    pub manual_url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScanReport {
    pub dependencies: Vec<DependencyStatus>,
    pub has_winget: bool,
    pub default_install_dir: String,
    pub all_required_installed: bool,
}

fn find_in_path(exe_name: &str) -> Option<PathBuf> {
    if let Ok(path_var) = env::var("PATH") {
        for dir in env::split_paths(&path_var) {
            let candidate = dir.join(exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

pub fn check_webview2() -> Option<String> {
    let keys = [
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        ),
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        ),
        (
            HKEY_CURRENT_USER,
            r"Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        ),
    ];

    for (root, subkey) in keys {
        if let Ok(key) = RegKey::predef(root).open_subkey(subkey) {
            if let Ok(pv) = key.get_value::<String, _>("pv") {
                if !pv.is_empty() && pv != "0.0.0.0" {
                    return Some(format!("v{}", pv));
                }
            }
        }
    }
    None
}

fn check_pwsh() -> Option<String> {
    let mut candidates = vec![
        PathBuf::from(r"C:\Program Files\PowerShell\7\pwsh.exe"),
        PathBuf::from(r"C:\Program Files\PowerShell\7-preview\pwsh.exe"),
    ];
    if let Ok(local) = env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(&local).join(r"Microsoft\WindowsApps\pwsh.exe"));
    }
    if let Ok(home) = env::var("USERPROFILE") {
        candidates.push(PathBuf::from(&home).join(r"scoop\shims\pwsh.exe"));
    }
    candidates
        .into_iter()
        .find(|p| p.is_file())
        .or_else(|| find_in_path("pwsh.exe"))
        .map(|p| p.to_string_lossy().to_string())
}

fn check_bash() -> Option<String> {
    let mut candidates = vec![
        PathBuf::from(r"C:\Program Files\Git\bin\bash.exe"),
        PathBuf::from(r"C:\Program Files\Git\usr\bin\bash.exe"),
        PathBuf::from(r"C:\Program Files (x86)\Git\bin\bash.exe"),
        PathBuf::from(r"C:\msys64\usr\bin\bash.exe"),
    ];
    if let Ok(home) = env::var("USERPROFILE") {
        candidates.push(PathBuf::from(&home).join(r"scoop\apps\git\current\bin\bash.exe"));
    }
    candidates
        .into_iter()
        .find(|p| p.is_file())
        .or_else(|| find_in_path("bash.exe"))
        .map(|p| p.to_string_lossy().to_string())
}

fn check_vcredist() -> Option<String> {
    let dll = PathBuf::from(r"C:\Windows\System32\vcruntime140.dll");
    if dll.is_file() {
        return Some("vcruntime140.dll".to_string());
    }
    None
}

fn check_modern_font() -> Option<String> {
    let dirs_to_check = [
        Some(PathBuf::from(r"C:\Windows\Fonts")),
        env::var("LOCALAPPDATA")
            .ok()
            .map(|l| PathBuf::from(l).join(r"Microsoft\Windows\Fonts")),
    ];

    for maybe_dir in dirs_to_check.into_iter().flatten() {
        if let Ok(entries) = std::fs::read_dir(maybe_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                if name.contains("cascadia") {
                    return Some("Cascadia Code".to_string());
                }
                if name.contains("jetbrainsmono") {
                    return Some("JetBrains Mono".to_string());
                }
            }
        }
    }
    None
}

fn check_winget() -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    Command::new("winget")
        .arg("--version")
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn scan_system() -> ScanReport {
    let wv2 = check_webview2();
    let pwsh = check_pwsh();
    let bash = check_bash();
    let vcredist = check_vcredist();
    let font = check_modern_font();

    let dependencies = vec![
        DependencyStatus {
            id: "webview2".into(),
            name_vi: "Microsoft Edge WebView2 Runtime".into(),
            name_en: "Microsoft Edge WebView2 Runtime".into(),
            desc_vi: "Thư viện dựng giao diện trong suốt và hiển thị Tiếng Việt Unicode".into(),
            desc_en: "Required for translucent UI rendering and Vietnamese Unicode IME".into(),
            required: true,
            installed: wv2.is_some(),
            detail: wv2.unwrap_or_default(),
            winget_id: "Microsoft.EdgeWebView2Runtime".into(),
            manual_url: "https://developer.microsoft.com/microsoft-edge/webview2/".into(),
        },
        DependencyStatus {
            id: "pwsh".into(),
            name_vi: "PowerShell 7 (pwsh)".into(),
            name_en: "PowerShell 7 (pwsh)".into(),
            desc_vi: "Shell mặc định khi mở VeloTerm".into(),
            desc_en: "Default shell when launching VeloTerm".into(),
            required: true,
            installed: pwsh.is_some(),
            detail: pwsh.unwrap_or_default(),
            winget_id: "Microsoft.PowerShell".into(),
            manual_url: "https://github.com/PowerShell/PowerShell/releases".into(),
        },
        DependencyStatus {
            id: "bash".into(),
            name_vi: "Git Bash (Bash Shell)".into(),
            name_en: "Git Bash (Bash Shell)".into(),
            desc_vi: "Tích hợp môi trường Bash ngay trong các tab VeloTerm".into(),
            desc_en: "Integrated Bash shell support inside VeloTerm tabs".into(),
            required: true,
            installed: bash.is_some(),
            detail: bash.unwrap_or_default(),
            winget_id: "Git.Git".into(),
            manual_url: "https://git-scm.com/download/win".into(),
        },
        DependencyStatus {
            id: "vcredist".into(),
            name_vi: "Visual C++ 2015–2022 Redistributable (x64)".into(),
            name_en: "Visual C++ 2015–2022 Redistributable (x64)".into(),
            desc_vi: "Thư viện hệ thống Windows để chạy ứng dụng Rust ổn định".into(),
            desc_en: "Windows runtime libraries required for native execution".into(),
            required: true,
            installed: vcredist.is_some(),
            detail: vcredist.unwrap_or_default(),
            winget_id: "Microsoft.VCRedist.2015+.x64".into(),
            manual_url: "https://aka.ms/vs/17/release/vc_redist.x64.exe".into(),
        },
        DependencyStatus {
            id: "font".into(),
            name_vi: "Phông chữ Cascadia Code / JetBrains Mono".into(),
            name_en: "Cascadia Code / JetBrains Mono Font".into(),
            desc_vi: "Khuyên dùng để hiển thị dấu Tiếng Việt và biểu tượng lập trình đẹp nhất".into(),
            desc_en: "Recommended monospace font for crisp Vietnamese diacritics".into(),
            required: false,
            installed: font.is_some(),
            detail: font.unwrap_or_default(),
            winget_id: "Microsoft.CascadiaCode".into(),
            manual_url: "https://github.com/microsoft/cascadia-code/releases".into(),
        },
    ];

    let all_required_installed = dependencies
        .iter()
        .filter(|d| d.required)
        .all(|d| d.installed);

    let default_install_dir = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files"))
        .join("VeloTerm")
        .to_string_lossy()
        .to_string();

    ScanReport {
        dependencies,
        has_winget: check_winget(),
        default_install_dir,
        all_required_installed,
    }
}
