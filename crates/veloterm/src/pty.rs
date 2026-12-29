use crate::config::AppConfig;
use crate::shells;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use portable_pty::{native_pty_system, CommandBuilder, MasterPty, PtySize};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;

#[derive(Debug, Clone)]
pub enum PtyEvent {
    Output { tab_id: u32, data_b64: String },
    Exit { tab_id: u32 },
}

pub struct PtySession {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn portable_pty::Child + Send + Sync>,
}

pub struct PtyManager {
    sessions: HashMap<u32, PtySession>,
}

impl PtyManager {
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
        }
    }

    pub fn spawn<F>(
        &mut self,
        tab_id: u32,
        shell_id: &str,
        cols: u16,
        rows: u16,
        config: &AppConfig,
        on_event: F,
    ) -> Result<(String, String), String>
    where
        F: Fn(PtyEvent) + Send + Sync + 'static,
    {
        let pty_system = native_pty_system();
        let size = PtySize {
            rows: rows.max(4),
            cols: cols.max(10),
            pixel_width: 0,
            pixel_height: 0,
        };

        let pair = pty_system
            .openpty(size)
            .map_err(|e| format!("Failed to open ConPTY: {}", e))?;

        let cwd: PathBuf = config.resolved_startup_dir();
        let cwd_str = cwd.to_string_lossy().to_string();

        let (mut cmd, resolved_shell_id) = build_shell_command(shell_id, config);
        cmd.cwd(&cwd);

        // Enforce full UTF-8 / Vietnamese and TrueColor support across all shells
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        cmd.env("LANG", "en_US.UTF-8");
        cmd.env("LC_ALL", "en_US.UTF-8");
        cmd.env("PYTHONIOENCODING", "utf-8");
        cmd.env("PYTHONUTF8", "1");
        cmd.env("VELOTERM", "1");

        let child = pair
            .slave
            .spawn_command(cmd)
            .map_err(|e| format!("Failed to spawn shell '{}': {}", resolved_shell_id, e))?;

        drop(pair.slave);

        let mut reader = pair
            .master
            .try_clone_reader()
            .map_err(|e| format!("Failed to clone PTY reader: {}", e))?;
        let writer = pair
            .master
            .take_writer()
            .map_err(|e| format!("Failed to take PTY writer: {}", e))?;

        let on_event = Arc::new(on_event);
        thread::spawn(move || {
            let mut buf = [0u8; 8192];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => {
                        on_event(PtyEvent::Exit { tab_id });
                        break;
                    }
                    Ok(n) => {
                        let data_b64 = BASE64.encode(&buf[..n]);
                        on_event(PtyEvent::Output { tab_id, data_b64 });
                    }
                    Err(_) => {
                        on_event(PtyEvent::Exit { tab_id });
                        break;
                    }
                }
            }
        });

        self.sessions.insert(
            tab_id,
            PtySession {
                master: pair.master,
                writer,
                child,
            },
        );

        Ok((resolved_shell_id, cwd_str))
    }

    pub fn write(&mut self, tab_id: u32, data: &[u8]) {
        if let Some(session) = self.sessions.get_mut(&tab_id) {
            let _ = session.writer.write_all(data);
            let _ = session.writer.flush();
        }
    }

    pub fn resize(&mut self, tab_id: u32, cols: u16, rows: u16) {
        if let Some(session) = self.sessions.get_mut(&tab_id) {
            let _ = session.master.resize(PtySize {
                rows: rows.max(4),
                cols: cols.max(10),
                pixel_width: 0,
                pixel_height: 0,
            });
        }
    }

    pub fn close(&mut self, tab_id: u32) {
        if let Some(mut session) = self.sessions.remove(&tab_id) {
            let _ = session.child.kill();
        }
    }

    pub fn close_all(&mut self) {
        let keys: Vec<u32> = self.sessions.keys().copied().collect();
        for id in keys {
            self.close(id);
        }
    }
}

fn build_shell_command(requested: &str, config: &AppConfig) -> (CommandBuilder, String) {
    let ps_init = if config.custom_prompt {
        r#"[Console]::InputEncoding = [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; $OutputEncoding = [System.Text.Encoding]::UTF8; chcp 65001 > $null; function global:prompt { $p = $executionContext.SessionState.Path.CurrentLocation.Path; $e = [char]27; $bel = [char]7; $u = $env:USERNAME; $h = $env:COMPUTERNAME; Write-Host -NoNewline "$e]9;9;$p$bel"; Write-Host -NoNewline "$u@$h" -ForegroundColor Green; Write-Host -NoNewline " "; Write-Host -NoNewline "$p" -ForegroundColor Blue; return " % " }; Clear-Host"#
    } else {
        r#"[Console]::InputEncoding = [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; $OutputEncoding = [System.Text.Encoding]::UTF8; chcp 65001 > $null; Clear-Host"#
    };

    match requested {
        "pwsh" => {
            if let Some(pwsh) = shells::find_pwsh() {
                let mut cmd = CommandBuilder::new(pwsh);
                cmd.args(["-NoLogo", "-NoExit", "-Command", ps_init]);
                return (cmd, "pwsh".to_string());
            }
            // Fallback to Windows PowerShell if PowerShell 7 is missing
            if let Some(ps) = shells::find_windows_powershell() {
                let mut cmd = CommandBuilder::new(ps);
                cmd.args(["-NoLogo", "-NoExit", "-Command", ps_init]);
                return (cmd, "powershell".to_string());
            }
            let mut cmd = CommandBuilder::new(shells::find_cmd());
            cmd.args(["/K", "chcp 65001 >nul"]);
            (cmd, "cmd".to_string())
        }
        "bash" => {
            if let Some(bash) = shells::find_bash() {
                let mut cmd = CommandBuilder::new(bash);
                cmd.env("CHERE_INVOKING", "1");
                cmd.env("MSYS", "enable_pcon");
                cmd.args(["--login", "-i"]);
                return (cmd, "bash".to_string());
            }
            let mut cmd = CommandBuilder::new(shells::find_cmd());
            cmd.args(["/K", "chcp 65001 >nul"]);
            (cmd, "cmd".to_string())
        }
        "powershell" => {
            if let Some(ps) = shells::find_windows_powershell() {
                let mut cmd = CommandBuilder::new(ps);
                cmd.args(["-NoLogo", "-NoExit", "-Command", ps_init]);
                return (cmd, "powershell".to_string());
            }
            let mut cmd = CommandBuilder::new(shells::find_cmd());
            cmd.args(["/K", "chcp 65001 >nul"]);
            (cmd, "cmd".to_string())
        }
        _ => {
            let mut cmd = CommandBuilder::new(shells::find_cmd());
            cmd.args(["/K", "chcp 65001 >nul"]);
            (cmd, "cmd".to_string())
        }
    }
}
