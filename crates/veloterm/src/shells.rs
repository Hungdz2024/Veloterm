use serde::{Deserialize, Serialize};
use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShellInfo {
    pub id: String,
    pub name: String,
    pub path: String,
    pub available: bool,
    pub badge: String,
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

fn first_existing(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates.iter().find(|p| p.is_file()).cloned()
}

pub fn find_pwsh() -> Option<PathBuf> {
    let mut candidates = vec![
        PathBuf::from(r"C:\Program Files\PowerShell\7\pwsh.exe"),
        PathBuf::from(r"C:\Program Files\PowerShell\7-preview\pwsh.exe"),
    ];
    if let Ok(local) = env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(&local).join(r"Microsoft\WindowsApps\pwsh.exe"));
    }
    if let Ok(home) = env::var("USERPROFILE") {
        candidates.push(PathBuf::from(&home).join(r"scoop\shims\pwsh.exe"));
        candidates.push(PathBuf::from(&home).join(r".dotnet\tools\pwsh.exe"));
    }
    first_existing(&candidates).or_else(|| find_in_path("pwsh.exe"))
}

pub fn find_bash() -> Option<PathBuf> {
    let mut candidates = vec![
        PathBuf::from(r"C:\Program Files\Git\bin\bash.exe"),
        PathBuf::from(r"C:\Program Files\Git\usr\bin\bash.exe"),
        PathBuf::from(r"C:\Program Files (x86)\Git\bin\bash.exe"),
        PathBuf::from(r"C:\msys64\usr\bin\bash.exe"),
    ];
    if let Ok(home) = env::var("USERPROFILE") {
        candidates.push(PathBuf::from(&home).join(r"scoop\apps\git\current\bin\bash.exe"));
        candidates.push(PathBuf::from(&home).join(r"scoop\apps\git\current\usr\bin\bash.exe"));
    }
    if let Ok(local) = env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(&local).join(r"Programs\Git\bin\bash.exe"));
    }
    first_existing(&candidates).or_else(|| find_in_path("bash.exe"))
}

pub fn find_cmd() -> PathBuf {
    if let Ok(comspec) = env::var("COMSPEC") {
        let p = PathBuf::from(comspec);
        if p.is_file() {
            return p;
        }
    }
    PathBuf::from(r"C:\Windows\System32\cmd.exe")
}

pub fn find_windows_powershell() -> Option<PathBuf> {
    let candidates = vec![PathBuf::from(
        r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe",
    )];
    first_existing(&candidates).or_else(|| find_in_path("powershell.exe"))
}

pub fn detect_shells() -> Vec<ShellInfo> {
    let pwsh = find_pwsh();
    let bash = find_bash();
    let cmd = find_cmd();
    let win_ps = find_windows_powershell();

    vec![
        ShellInfo {
            id: "pwsh".to_string(),
            name: "PowerShell 7".to_string(),
            path: pwsh
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
            available: pwsh.is_some(),
            badge: "PS7".to_string(),
        },
        ShellInfo {
            id: "bash".to_string(),
            name: "Bash".to_string(),
            path: bash
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
            available: bash.is_some(),
            badge: "SH".to_string(),
        },
        ShellInfo {
            id: "cmd".to_string(),
            name: "Command Prompt (CMD)".to_string(),
            path: cmd.to_string_lossy().to_string(),
            available: cmd.is_file(),
            badge: "CMD".to_string(),
        },
        ShellInfo {
            id: "powershell".to_string(),
            name: "Windows PowerShell".to_string(),
            path: win_ps
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
            available: win_ps.is_some(),
            badge: "PS".to_string(),
        },
    ]
}
