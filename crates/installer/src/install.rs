use std::fs;
use std::io::{BufRead, BufReader};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
use winreg::RegKey;

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[cfg(feature = "embed-app")]
const EMBEDDED_APP: &[u8] = include_bytes!("../../../target/release/veloterm.exe");

pub fn browse_folder(initial: &str) -> Option<String> {
    let escaped = initial.replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.FolderBrowserDialog; $d.Description = 'Select VeloTerm installation folder'; if (Test-Path '{}') {{ $d.SelectedPath = '{}' }}; if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ Write-Output $d.SelectedPath }}",
        escaped, escaped
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let selected = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if selected.is_empty() {
        None
    } else {
        Some(selected)
    }
}

pub fn install_winget_package<F>(winget_id: &str, on_log: F) -> Result<(), String>
where
    F: Fn(String),
{
    on_log(format!("> winget install --id {} -e", winget_id));
    let mut child = Command::new("winget")
        .args([
            "install",
            "--id",
            winget_id,
            "-e",
            "--accept-source-agreements",
            "--accept-package-agreements",
            "--silent",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to launch winget: {}", e))?;

    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                on_log(trimmed.to_string());
            }
        }
    }

    let status = child.wait().map_err(|e| e.to_string())?;
    if status.success() {
        on_log(format!("✓ Installed {}", winget_id));
        Ok(())
    } else {
        Err(format!(
            "winget exited with code {:?} for {}",
            status.code(),
            winget_id
        ))
    }
}

fn create_shortcut(lnk_path: &Path, target_exe: &Path, description: &str) -> Result<(), String> {
    let lnk_str = lnk_path.to_string_lossy().replace('\'', "''");
    let exe_str = target_exe.to_string_lossy().replace('\'', "''");
    let work_dir = target_exe
        .parent()
        .map(|p| p.to_string_lossy().replace('\'', "''"))
        .unwrap_or_default();
    let desc_str = description.replace('\'', "''");

    let script = format!(
        "$ws = New-Object -ComObject WScript.Shell; $sc = $ws.CreateShortcut('{}'); $sc.TargetPath = '{}'; $sc.WorkingDirectory = '{}'; $sc.Description = '{}'; $sc.Save()",
        lnk_str, exe_str, work_dir, desc_str
    );

    let output = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

fn add_to_user_path(dir: &str) -> Result<(), String> {
    let env_key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags("Environment", KEY_READ | KEY_WRITE)
        .map_err(|e| e.to_string())?;
    let current: String = env_key.get_value("Path").unwrap_or_default();
    let norm = dir.trim_end_matches('\\').to_ascii_lowercase();
    let exists = current
        .split(';')
        .any(|p| p.trim().trim_end_matches('\\').to_ascii_lowercase() == norm);
    if !exists {
        let updated = if current.trim().is_empty() {
            dir.to_string()
        } else if current.ends_with(';') {
            format!("{}{}", current, dir)
        } else {
            format!("{};{}", current, dir)
        };
        env_key.set_value("Path", &updated).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn perform_install<F>(
    install_dir: &str,
    create_desktop: bool,
    create_start_menu: bool,
    auto_start: bool,
    add_path: bool,
    on_progress: F,
) -> Result<String, String>
where
    F: Fn(u8, String),
{
    let target_dir = PathBuf::from(install_dir.trim());
    if target_dir.as_os_str().is_empty() {
        return Err("Install directory cannot be empty".to_string());
    }

    // Step 1: Stop any running veloterm.exe so file replacement always succeeds
    on_progress(12, "Stopping running VeloTerm instances...".to_string());
    let _ = Command::new("taskkill")
        .args(["/F", "/IM", "veloterm.exe"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    fs::create_dir_all(&target_dir)
        .map_err(|e| format!("Cannot create directory {}: {}", target_dir.display(), e))?;

    // Step 2: Write veloterm.exe
    let target_exe = target_dir.join("veloterm.exe");
    on_progress(35, format!("Extracting veloterm.exe to {}...", target_dir.display()));

    #[cfg(feature = "embed-app")]
    {
        fs::write(&target_exe, EMBEDDED_APP)
            .map_err(|e| format!("Failed to write veloterm.exe: {}", e))?;
    }

    #[cfg(not(feature = "embed-app"))]
    {
        let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let sibling = current_exe
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("veloterm.exe");
        if !sibling.is_file() {
            return Err(format!(
                "veloterm.exe not found next to installer ({}).",
                sibling.display()
            ));
        }
        fs::copy(&sibling, &target_exe)
            .map_err(|e| format!("Failed to copy veloterm.exe: {}", e))?;
    }

    let meta = fs::metadata(&target_exe)
        .map_err(|e| format!("Installation verification failed: {}", e))?;
    if meta.len() == 0 {
        return Err("Extracted veloterm.exe is empty.".to_string());
    }
    let size_kb = (meta.len() / 1024) as u32;

    // Step 3: Shortcuts
    on_progress(58, "Creating Windows shortcuts...".to_string());
    if create_desktop {
        if let Some(desktop) = dirs::desktop_dir() {
            let lnk = desktop.join("VeloTerm.lnk");
            create_shortcut(&lnk, &target_exe, "VeloTerm - Translucent Rust Terminal")?;
        }
    }

    if create_start_menu {
        if let Some(roaming) = dirs::config_dir() {
            let start_menu = roaming.join(r"Microsoft\Windows\Start Menu\Programs");
            let _ = fs::create_dir_all(&start_menu);
            let lnk = start_menu.join("VeloTerm.lnk");
            create_shortcut(&lnk, &target_exe, "VeloTerm - Translucent Rust Terminal")?;
        }
    }

    // Step 4: PATH & Startup
    on_progress(76, "Configuring Startup & PATH...".to_string());
    if add_path {
        let _ = add_to_user_path(&target_dir.to_string_lossy());
    }

    if auto_start {
        if let Ok((run_key, _)) = RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")
        {
            let val = format!("\"{}\"", target_exe.display());
            let _ = run_key.set_value("VeloTerm", &val);
        }
    }

    // Step 5: Write clean uninstaller script & register in Windows Installed Apps
    on_progress(90, "Registering in Windows Apps & Features...".to_string());
    let uninstall_ps1 = target_dir.join("uninstall.ps1");
    let desktop_lnk = dirs::desktop_dir()
        .map(|d| d.join("VeloTerm.lnk").to_string_lossy().to_string())
        .unwrap_or_default();
    let start_lnk = dirs::config_dir()
        .map(|d| {
            d.join(r"Microsoft\Windows\Start Menu\Programs\VeloTerm.lnk")
                .to_string_lossy()
                .to_string()
        })
        .unwrap_or_default();

    let uninst_script = format!(
        r#"Stop-Process -Name "veloterm" -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 400
Remove-Item -Force -ErrorAction SilentlyContinue '{}'
Remove-Item -Force -ErrorAction SilentlyContinue '{}'
Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'VeloTerm' -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\VeloTerm' -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force '{}' -ErrorAction SilentlyContinue
"#,
        desktop_lnk.replace('\'', "''"),
        start_lnk.replace('\'', "''"),
        target_dir.to_string_lossy().replace('\'', "''"),
    );
    let _ = fs::write(&uninstall_ps1, uninst_script);

    if let Ok((uninst_key, _)) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\VeloTerm")
    {
        let _ = uninst_key.set_value("DisplayName", &"VeloTerm");
        let _ = uninst_key.set_value("DisplayVersion", &"1.0.0");
        let _ = uninst_key.set_value("Publisher", &"VeloTerm");
        let _ = uninst_key.set_value("InstallLocation", &target_dir.to_string_lossy().to_string());
        let _ = uninst_key.set_value("DisplayIcon", &target_exe.to_string_lossy().to_string());
        let _ = uninst_key.set_value("EstimatedSize", &size_kb);
        let _ = uninst_key.set_value("NoModify", &1u32);
        let _ = uninst_key.set_value("NoRepair", &1u32);
        let uninst_cmd = format!(
            "powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File \"{}\"",
            uninstall_ps1.display()
        );
        let _ = uninst_key.set_value("UninstallString", &uninst_cmd);
    }

    on_progress(100, "Installation complete!".to_string());
    Ok(target_exe.to_string_lossy().to_string())
}

pub fn launch_installed(exe_path: &str) {
    let _ = Command::new(exe_path).spawn();
}
