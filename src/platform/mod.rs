// Platform abstraction layer for cross-platform input simulation

// Always include Linux module
pub mod linux;

// Only include Windows module on Windows
#[cfg(target_os = "windows")]
pub mod windows;

/// Trait for platform-specific input simulation
pub trait InputSimulator: Send + Sync {
    /// Check if the simulator is available on this system
    fn is_available(&self) -> bool;

    /// Set up any required daemons or services
    fn setup(&mut self) -> Result<(), String>;

    /// Simulate a keypress to keep the system awake
    fn simulate_keypress(&self) -> Result<(), String>;

    /// Clean up any resources (daemons, etc.)
    fn cleanup(&mut self);
}

/// Factory function to create the appropriate simulator for the current platform
#[cfg(target_os = "linux")]
pub fn create_simulator() -> Box<dyn InputSimulator> {
    Box::new(linux::LinuxSimulator::new())
}

#[cfg(target_os = "windows")]
pub fn create_simulator() -> Box<dyn InputSimulator> {
    Box::new(windows::WindowsSimulator::new())
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub fn create_simulator() -> Box<dyn InputSimulator> {
    compile_error!("Unsupported platform. Only Linux and Windows are currently supported.");
}
