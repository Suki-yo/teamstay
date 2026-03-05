use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VIRTUAL_KEY,
    VK_SHIFT,
};

use crate::platform::InputSimulator;

pub struct WindowsSimulator;

impl WindowsSimulator {
    pub fn new() -> Self {
        Self
    }

    fn send_key(&self, vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> Result<(), String> {
        unsafe {
            let input = INPUT {
                r#type: 1, // INPUT_KEYBOARD
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: vk,
                        wScan: 0,
                        dwFlags: flags,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            };

            let result = SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
            if result == 0 {
                return Err("SendInput failed".to_string());
            }
        }
        Ok(())
    }
}

impl InputSimulator for WindowsSimulator {
    fn is_available(&self) -> bool {
        // Windows input is always available
        true
    }

    fn setup(&mut self) -> Result<(), String> {
        // No setup needed on Windows
        Ok(())
    }

    fn simulate_keypress(&self) -> Result<(), String> {
        // Press and release Shift key
        self.send_key(VK_SHIFT, KEYBD_EVENT_FLAGS::default())?;
        self.send_key(VK_SHIFT, KEYEVENTF_KEYUP)?;
        Ok(())
    }

    fn cleanup(&mut self) {
        // No cleanup needed on Windows
    }
}
