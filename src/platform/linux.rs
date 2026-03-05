use std::fs;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use crate::platform::InputSimulator;

pub struct LinuxSimulator {
    ydotoold_pid: Option<u32>,
    socket_path: String,
    needs_sudo: bool,
}

impl LinuxSimulator {
    pub fn new() -> Self {
        let uid = Self::get_uid();
        Self {
            ydotoold_pid: None,
            socket_path: format!("/run/user/{}/.ydotool_socket", uid),
            needs_sudo: false,
        }
    }

    fn get_uid() -> String {
        Command::new("id")
            .arg("-u")
            .output()
            .ok()
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "1000".to_string())
    }

    fn is_ydotoold_running(&self) -> bool {
        Command::new("pgrep")
            .arg("x")
            .arg("ydotoold")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    fn is_user_in_input_group(&self) -> bool {
        Command::new("groups")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .ok()
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .map(|output| output.split_whitespace().any(|g| g == "input"))
            .unwrap_or(false)
    }

    fn get_socket_owner(&self) -> Option<String> {
        Command::new("stat")
            .args(["-c", "%U", &self.socket_path])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .ok()
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .map(|s| s.trim().to_string())
    }

    fn start_ydotoold(&mut self) -> Result<(), String> {
        if self.is_ydotoold_running() {
            return Ok(());
        }

        self.needs_sudo = !self.is_user_in_input_group();

        let (cmd, args) = if self.needs_sudo {
            ("sudo", vec!["ydotoold"])
        } else {
            ("ydotoold", vec![])
        };

        let child = Command::new(cmd)
            .args(&args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to start ydotoold: {}", e))?;

        self.ydotoold_pid = Some(child.id());

        // Give it time to start
        thread::sleep(Duration::from_secs(if self.needs_sudo { 2 } else { 1 }));

        // Wait for socket to appear and verify it's a socket
        use std::os::unix::fs::FileTypeExt;
        for _ in 0..10 {
            if let Ok(metadata) = fs::metadata(&self.socket_path) {
                if metadata.file_type().is_socket() {
                    break;
                }
            }
            thread::sleep(Duration::from_millis(500));
        }

        // Fix permissions if root-owned
        if self.get_socket_owner().as_deref() == Some("root") {
            let _ = Command::new("sudo")
                .args(["chmod", "666", &self.socket_path])
                .status();
        }

        Ok(())
    }

    fn update_needs_sudo(&mut self) {
        self.needs_sudo = self.get_socket_owner().as_deref() == Some("root");
    }
}

impl InputSimulator for LinuxSimulator {
    fn is_available(&self) -> bool {
        // Check if ydotool is available
        Command::new("which")
            .arg("ydotool")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    fn setup(&mut self) -> Result<(), String> {
        if !self.is_available() {
            return Err("ydotool is not installed. Install it with: sudo pacman -S ydotool".to_string());
        }
        self.start_ydotoold()?;
        self.update_needs_sudo();
        Ok(())
    }

    fn simulate_keypress(&self) -> Result<(), String> {
        let (cmd, args) = if self.needs_sudo {
            ("sudo", vec!["ydotool", "key", "Shift_L"])
        } else {
            ("ydotool", vec!["key", "Shift_L"])
        };

        Command::new(cmd)
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|e| format!("Failed to simulate keypress: {}", e))?;

        Ok(())
    }

    fn cleanup(&mut self) {
        if let Some(pid) = self.ydotoold_pid {
            let _ = Command::new("kill")
                .arg(pid.to_string())
                .status();
            self.ydotoold_pid = None;
        }
    }
}
