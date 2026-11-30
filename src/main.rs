use std::env; use std::fs; use std::path::PathBuf;
fn state_path() -> PathBuf { dirs::state_dir().map(|p| p.join("sigmaos/bluetooth.json")).unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/bluetooth.json"))) }
fn load() -> sigmaos_bluetooth::BluetoothConfig {
    let path = state_path();
    if path.exists() { sigmaos_bluetooth::BluetoothConfig::from_json(&fs::read_to_string(&path).unwrap_or_default()).unwrap_or_default() }
    else { sigmaos_bluetooth::BluetoothConfig::new() }
}
fn save(cfg: &sigmaos_bluetooth::BluetoothConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() { eprintln!("usage: sigmaos-bluetooth <command>\ncommands: add list enable disable path"); return Ok(()); }
    match args[0].as_str() {
        "add" => {
            if args.len() < 5 { return Err("usage: sigmaos-bluetooth add <id> <name> <mac> <paired>".into()); }
            let mut cfg = load();
            cfg.add_device(sigmaos_bluetooth::BluetoothDevice { id: args[1].clone(), name: args[2].clone(), mac: args[3].clone(), paired: args[4] == "true" })?;
            save(&cfg)?;
            println!("device '{}' added", args[1]);
        }
        "list" => { for dev in load().list_devices() { println!("{}: {} ({}) {}", dev.id, dev.name, dev.mac, if dev.paired { "[paired]" } else { "" }); } }
        "enable" => { let mut cfg = load(); cfg.enabled = true; save(&cfg)?; println!("bluetooth enabled"); }
        "disable" => { let mut cfg = load(); cfg.enabled = false; save(&cfg)?; println!("bluetooth disabled"); }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
