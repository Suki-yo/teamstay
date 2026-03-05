use std::env;
use std::process::Command;
use std::thread;
use std::time::Duration;
use std::sync::{Arc, Mutex};

use colored::Colorize;

mod platform;

// ============================================================================
// Utilities
// ============================================================================

fn get_timestamp() -> String {
    #[cfg(unix)]
    {
        Command::new("date")
            .args(["+%H:%M:%S"])
            .output()
            .ok()
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "??:??:??".to_string())
    }

    #[cfg(windows)]
    {
        use std::process::Stdio;
        Command::new("powershell")
            .args(["-Command", "Get-Date -Format 'HH:mm:ss'"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .ok()
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "??:??:??".to_string())
    }
}

fn parse_interval(arg: &str) -> Result<u64, String> {
    let value = arg.parse::<u64>()
        .map_err(|_| "Interval must be a positive number".to_string())?;

    if value == 0 {
        return Err("Interval must be greater than 0".to_string());
    }

    Ok(value)
}

// ============================================================================
// Main
// ============================================================================

fn main() {
    // Parse CLI arguments
    let args: Vec<String> = env::args().collect();

    let interval = match args.get(1) {
        Some(arg) => match parse_interval(arg) {
            Ok(seconds) => seconds,
            Err(e) => {
                eprintln!("{} {}", "Error:".red(), e);
                std::process::exit(1);
            }
        },
        None => 60,
    };

    // Create platform-specific simulator
    let simulator = Arc::new(Mutex::new(platform::create_simulator()));

    // Print banner
    println!("{}", "=== Teams Keep-Alive ===".green());
    println!("Interval: {} seconds\n", interval);

    // Check availability and setup
    {
        let mut simulator = simulator.lock().unwrap();
        if !simulator.is_available() {
            eprintln!("{} Platform requirements not met", "Error:".red());
            std::process::exit(1);
        }

        if let Err(e) = simulator.setup() {
            eprintln!("{} {}", "Error:".red(), e);
            std::process::exit(1);
        }
    }

    // Set up signal handler (Unix only)
    #[cfg(unix)]
    {
        use signal_hook::consts::SIGINT;
        use signal_hook::iterator::Signals;

        let simulator = simulator.clone();
        thread::spawn(move || {
            let mut signals = Signals::new([SIGINT]).expect("Failed to register signal handler");
            if signals.forever().next().is_some() {
                println!("\n{}", "Stopping...".yellow());
                simulator.lock().unwrap().cleanup();
                std::process::exit(0);
            }
        });
    }

    // Run keep-alive loop
    println!("{}", "Ready! Keeping Teams green.".green());
    println!("Press Ctrl+C to stop\n");

    loop {
        thread::sleep(Duration::from_secs(interval));

        let simulator = simulator.lock().unwrap();
        match simulator.simulate_keypress() {
            Ok(()) => {
                println!("[{}] Keep-alive sent", get_timestamp());
            }
            Err(e) => {
                eprintln!("{} {}", "Error:".red(), e);
            }
        }
    }
}
