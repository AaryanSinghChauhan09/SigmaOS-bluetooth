use sigmaos_bluetooth::{BluetoothDevice, BluetoothManager, DeviceType};
use std::path::PathBuf;
use std::process;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands:");
        eprintln!("  add <name> <mac> <type> - Add a bluetooth device");
        eprintln!("  remove <id> - Remove a device");
        eprintln!("  list - List all devices");
        eprintln!("  list-paired - List paired devices");
        eprintln!("  list-connected - List connected devices");
        eprintln!("  list-by-type <type> - List devices by type");
        eprintln!("  pair <id> - Pair a device");
        eprintln!("  unpair <id> - Unpair a device");
        eprintln!("  connect <id> - Connect a device");
        eprintln!("  disconnect <id> - Disconnect a device");
        eprintln!("  enable - Enable bluetooth");
        eprintln!("  disable - Disable bluetooth");
        eprintln!("  enable-discoverable - Enable discoverable mode");
        eprintln!("  disable-discoverable - Disable discoverable mode");
        eprintln!("  enable-pairable - Enable pairable mode");
        eprintln!("  disable-pairable - Disable pairable mode");
        eprintln!("  status - Show bluetooth status");
        process::exit(1);
    }

    let config_path = dirs::state_dir()
        .map(|p| p.join("sigmaos/bluetooth.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/bluetooth.json"));

    let mut manager = match BluetoothManager::new(config_path) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to initialize bluetooth manager: {}", e);
            process::exit(1);
        }
    };

    let result = match args[1].as_str() {
        "add" => {
            if args.len() < 5 {
                eprintln!("Usage: {} add <name> <mac> <type>", args[0]);
                process::exit(1);
            }
            let device_type = DeviceType::parse(&args[4]);
            let device = BluetoothDevice::new(args[2].clone(), args[3].clone(), device_type)?;
            manager.add_device(device)?;
            manager.save()?;
            println!("Device added successfully");
            Ok(())
        }
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove <id>", args[0]);
                process::exit(1);
            }
            let removed = manager.remove_device(&args[2])?;
            if removed {
                manager.save()?;
                println!("Device removed successfully");
            } else {
                eprintln!("Device not found");
                process::exit(1);
            }
            Ok(())
        }
        "list" => {
            let devices = manager.list_devices();
            println!("Bluetooth Devices: {}", devices.len());
            for device in devices {
                println!(
                    "  {}: {} ({}) - {:?} - Paired: {} - Connected: {}",
                    device.id,
                    device.name,
                    device.mac,
                    device.device_type,
                    device.paired,
                    device.is_connected()
                );
            }
            Ok(())
        }
        "list-paired" => {
            let devices = manager.list_paired_devices();
            println!("Paired Devices: {}", devices.len());
            for device in devices {
                println!(
                    "  {}: {} ({}) - {:?}",
                    device.id, device.name, device.mac, device.device_type
                );
            }
            Ok(())
        }
        "list-connected" => {
            let devices = manager.list_connected_devices();
            println!("Connected Devices: {}", devices.len());
            for device in devices {
                println!(
                    "  {}: {} ({}) - {:?}",
                    device.id, device.name, device.mac, device.device_type
                );
            }
            Ok(())
        }
        "list-by-type" => {
            if args.len() < 3 {
                eprintln!("Usage: {} list-by-type <type>", args[0]);
                process::exit(1);
            }
            let device_type = DeviceType::parse(&args[2]);
            let devices = manager.config.list_devices_by_type(&device_type);
            println!(
                "Devices of type {}: {}",
                device_type.as_str(),
                devices.len()
            );
            for device in devices {
                println!("  {}: {} ({})", device.id, device.name, device.mac);
            }
            Ok(())
        }
        "pair" => {
            if args.len() < 3 {
                eprintln!("Usage: {} pair <id>", args[0]);
                process::exit(1);
            }
            let paired = manager.pair_device(&args[2])?;
            if paired {
                manager.save()?;
                println!("Device paired successfully");
            } else {
                eprintln!("Device not found");
                process::exit(1);
            }
            Ok(())
        }
        "unpair" => {
            if args.len() < 3 {
                eprintln!("Usage: {} unpair <id>", args[0]);
                process::exit(1);
            }
            let unpaired = manager.unpair_device(&args[2])?;
            if unpaired {
                manager.save()?;
                println!("Device unpaired successfully");
            } else {
                eprintln!("Device not found");
                process::exit(1);
            }
            Ok(())
        }
        "connect" => {
            if args.len() < 3 {
                eprintln!("Usage: {} connect <id>", args[0]);
                process::exit(1);
            }
            let connected = manager.connect_device(&args[2])?;
            if connected {
                manager.save()?;
                println!("Device connected successfully");
            } else {
                eprintln!("Device not found");
                process::exit(1);
            }
            Ok(())
        }
        "disconnect" => {
            if args.len() < 3 {
                eprintln!("Usage: {} disconnect <id>", args[0]);
                process::exit(1);
            }
            let disconnected = manager.disconnect_device(&args[2])?;
            if disconnected {
                manager.save()?;
                println!("Device disconnected successfully");
            } else {
                eprintln!("Device not found");
                process::exit(1);
            }
            Ok(())
        }
        "enable" => {
            manager.enable();
            manager.save()?;
            println!("Bluetooth enabled");
            Ok(())
        }
        "disable" => {
            manager.disable();
            manager.save()?;
            println!("Bluetooth disabled");
            Ok(())
        }
        "enable-discoverable" => {
            manager.enable_discoverable();
            manager.save()?;
            println!("Discoverable mode enabled");
            Ok(())
        }
        "disable-discoverable" => {
            manager.disable_discoverable();
            manager.save()?;
            println!("Discoverable mode disabled");
            Ok(())
        }
        "enable-pairable" => {
            manager.enable_pairable();
            manager.save()?;
            println!("Pairable mode enabled");
            Ok(())
        }
        "disable-pairable" => {
            manager.disable_pairable();
            manager.save()?;
            println!("Pairable mode disabled");
            Ok(())
        }
        "status" => {
            println!("Bluetooth Status:");
            println!("  Enabled: {}", manager.is_enabled());
            println!("  Discoverable: {}", manager.is_discoverable());
            println!("  Pairable: {}", manager.is_pairable());
            println!("  Total devices: {}", manager.list_devices().len());
            println!("  Paired devices: {}", manager.list_paired_devices().len());
            println!(
                "  Connected devices: {}",
                manager.list_connected_devices().len()
            );
            Ok(())
        }
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    };

    result
}
