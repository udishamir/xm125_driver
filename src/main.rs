/*
    XM125 Coherent Phase Radar Driver Interface

    This is demo interface for the driver

    Copyright (c) 2025, Ehud (Udi) Shamir
    All rights reserved.

    Redistribution and use in source and binary forms, with or without
    modification, are permitted provided that the following conditions are met:

    1. Redistributions of source code must retain the above copyright notice,
    this list of conditions and the following disclaimer.

    2. Redistributions in binary form must reproduce the above copyright notice,
    this list of conditions and the following disclaimer in the documentation
    and/or other materials provided with the distribution.

    3. Neither the name of the copyright holder nor the names of its
    contributors may be used to endorse or promote products derived from
    this software without specific prior written permission.

    THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
    AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO,
    THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR
    PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR
    CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
    EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
    PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS;
    OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
    WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR
    OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF
    ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
 */

use fuzzy_xm125::{XM125Driver, XM125Error, ProximityData};
use std::env::args;
use std::time::{Duration, Instant};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};

fn main() -> Result<(), Box<dyn std::error::Error>> {

    println!("Coherent Phase Radar Interface by Ehud (Udi) Shamir 2025(c)\n");

    let devices = XM125Driver::find_available_tty_usb_devices();
    if !devices.is_empty() {
        print!("Available devices:");
        for device in devices {
            println!("{}", device);
        }
    } else {
        println!("Error: no serial ports available, bailing out");
        std::process::exit(-1);
    }

    let args: Vec<String> = args().collect();

    if args.len() == 2 && (args[1] == "--help" || args[1] == "-h") {
        println!("\nUsage:");
        println!("{}              Auto-detect device and start presence detection", args[0]);
        println!("{} <port>       Use specific port (e.g., /dev/ttyUSB1)", args[0]);
        println!("{} --version    Show device firmware version and exit", args[0]);
        println!("{} --help       Show this help message", args[0]);
        println!("\nExamples:");
        println!("{}              # Auto-detect and start monitoring", args[0]);
        println!("{} /dev/ttyUSB0 # Use specific device", args[0]);

        return Ok(());
    }

    // Check for --version flag
    if args.len() == 2 && args[1] == "--version" {
        // Get device and show version info only
        let devices = XM125Driver::find_available_tty_usb_devices();
        if devices.is_empty() {
            eprintln!("No ttyUSB devices found. Please connect the XM125 device.");
            std::process::exit(1);
        }

        let port_name = if devices.len() == 1 {
            devices[0].clone()
        } else {
            println!("Multiple devices found, using: {}", devices[0]);
            devices[0].clone()
        };

        println!("XM125 Device Information");
        let mut driver = XM125Driver::new(&port_name, 115200)?;

        match driver.get_system_info() {
            Ok(info) => {
                println!("Firmware: {}", info.rss_version);
                println!("Hardware: {}", info.hw);
                println!("Sensor: {}", info.sensor);
                println!("Max Baud: {}", info.max_baudrate);
            },
            Err(e) => {
                eprintln!("Failed to query device: {}", e);
                std::process::exit(1);
            },
        }
        return Ok(());
    }



    // Check for invalid arguments
    if args.len() > 2 {
        eprintln!("Error: Too many arguments");
        eprintln!("Run '{} --help' for usage information", args[0]);
        std::process::exit(1);
    }

    // Determine port to use
    let port_name = if args.len() == 2 {
        // Manual port specified - validate it starts with /dev/
        if !args[1].starts_with("/dev/") {
            eprintln!("Error: Invalid port '{}'. Port should be a device path like /dev/ttyUSB0", args[1]);
            eprintln!("Run '{} --help' for usage information", args[0]);
            std::process::exit(1);
        }
        args[1].clone()
    } else {
        // Auto-detect
        let devices = XM125Driver::find_available_tty_usb_devices();
        if devices.is_empty() {
            eprintln!("No ttyUSB devices found. Please connect the XM125 device.");
            eprintln!("\nUsage:");
            eprintln!("{} [port] # Use specific port", args[0]);
            eprintln!("{} --version # Show device version", args[0]);
            eprintln!("{} --help # Show help", args[0]);
            std::process::exit(1);
        } else if devices.len() == 1 {
            println!("Auto-detected device: {}", devices[0]);
            devices[0].clone()
        } else {
            println!("Multiple ttyUSB devices found:");
            for device in &devices {
                println!("  {}", device);
            }
            eprintln!("Please specify which device to use: {} <port>", args[0]);
            std::process::exit(1);
        }
    };

    // Expect 115200 baud
    let driver = Arc::new(Mutex::new(XM125Driver::new(&port_name, 115200)?));
    let running = Arc::new(AtomicBool::new(true));

    // Set up Ctrl+C handler for proper cleanup
    let driver_clone = Arc::clone(&driver);
    let running_clone = Arc::clone(&running);
    ctrlc::set_handler(move || {
        println!("\nInterrupt received, stopping...");
        running_clone.store(false, Ordering::SeqCst);

        // Aggressive cleanup - multiple attempts
        if let Ok(mut driver) = driver_clone.lock() {
            println!("Stopping streaming...");

            // Send stop command multiple times aggressively
            for _ in 0..5 {
                let _ = driver.stop_streaming();
                std::thread::sleep(Duration::from_millis(100));
            }

            // Force close the port
            drop(driver);
        }

        println!("Cleanup complete");
        println!("If device seems unresponsive on next run:");
        println!("Press RST button on device to reset");

        std::process::exit(0);
    })?;

    // Clean up any previous session first, the XM125 tend to hang and require reset if the cleaning fails.
    print!("Initializing device: ");
    match driver.lock().unwrap().reset_session() {
        Ok(_) => println!("Device ready ..."),
        Err(e) => {
            println!("Reset failed: {}", e);
            println!("Device may require USB reconnection !!!");
            return Err(e.into());
        }
    }

    // Quick system info check
    match driver.lock().unwrap().get_system_info() {
        Ok(info) => {
            println!("Firmware: {}", info.rss_version);
        },
        Err(e) => {
            eprintln!("Failed to query system info: {}", e);
            return Err(e.into());
        },
    }

    println!("\nStarting presence detection...");
    match driver.lock().unwrap().start_streaming() {
        Ok(_) => println!("Streaming started"),
        Err(e) => {
            eprintln!(" Failed to start streaming: {}", e);
            return Err(e.into());
        }
    }

    println!("\nMonitoring presence (Ctrl+C to stop):");
    println!("Time | Status      | Distance | Signal");
    println!("-----|-------------|----------|-------");

    let start = Instant::now();
    let mut detection_count = 0;
    let mut frame_count = 0;
    let mut last_presence = false;

    // Monitor continuously until Ctrl+C
    while running.load(Ordering::SeqCst) {
        match driver.lock().unwrap().read_proximity() {
            Ok(ProximityData { presence_detected, distance, signal_strength, .. }) => {
                frame_count += 1;
                let elapsed = start.elapsed().as_secs();

                if presence_detected {
                    detection_count += 1;
                }

                // Show activity on state change or periodically
                if presence_detected != last_presence || (frame_count % 50 == 0) {
                    last_presence = presence_detected;

                    let status = if presence_detected {
                        "DETECTED"
                    } else {
                        "No presence"
                    };

                    let dist_str = distance.map_or("-".to_string(), |d| format!("{:.2}m", d));

                    println!("{:>3}s | {} | {:>8} | {:>5.1}",
                             elapsed, status, dist_str, signal_strength);
                }
            }
            Err(XM125Error::Timeout) => {
                // No data available, continue
            }
            Err(e) => {
                eprintln!("Error reading stream: {}", e);
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }

    // Stop streaming
    println!("\nStopping...");
    let _ = driver.lock().unwrap().stop_streaming();

    if frame_count > 0 {
        println!("Total frames: {}, Detections: {}", frame_count, detection_count);
    }

    // Final cleanup to leave device in good state
    match driver.lock().unwrap().reset_session() {
        Ok(_) => println!("Device cleanup complete"),
        Err(_) => println!("Cleanup incomplete, may need USB reconnect"),
    }

    Ok(())
}