// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! sigmaos-bluetooth — SigmaOS Bluetooth control CLI.
//!
//! bluetoothctl-lite over the org.bluez D-Bus API: adapter power /
//! discoverable / pairable / scan, device list/info, pair/connect/
//! disconnect/remove. Device args accept a MAC or name substring.

use std::collections::HashMap;
use std::env;
use std::process::ExitCode;

use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue};

const VERSION: &str = "sigmaos-bluetooth 0.2.0";
const BLUEZ: &str = "org.bluez";
const ADAPTER_PATH: &str = "/org/bluez/hci0";
const ADAPTER_IFACE: &str = "org.bluez.Adapter1";
const DEVICE_IFACE: &str = "org.bluez.Device1";
const OM_IFACE: &str = "org.freedesktop.DBus.ObjectManager";

type ManagedObjects = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>;

const USAGE: &str = "\
sigmaos-bluetooth — SigmaOS Bluetooth control (bluez D-Bus)

USAGE:
    sigmaos-bluetooth devices                     List adapter + known devices
    sigmaos-bluetooth info <device>               Show device properties
    sigmaos-bluetooth power <on|off|toggle>       Adapter power
    sigmaos-bluetooth pairable <on|off>           Adapter pairable mode
    sigmaos-bluetooth discoverable <on|off>       Adapter discoverable mode
    sigmaos-bluetooth scan <on|off>               Start/stop discovery
    sigmaos-bluetooth pair <device>               Pair with device
    sigmaos-bluetooth connect <device>            Connect device
    sigmaos-bluetooth disconnect <device>         Disconnect device
    sigmaos-bluetooth remove <device>             Remove paired device
    sigmaos-bluetooth --help | --version

<device> accepts a MAC address (AA:BB:.. or AA_BB_..) or a
name/alias substring.
";

fn runtime() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("runtime init failed: {e}"))
}

async fn proxy_result(
    conn: &zbus::Connection,
    path: &str,
    iface: &str,
) -> Result<zbus::Proxy<'static>, String> {
    zbus::Proxy::new_owned(
        conn.clone(),
        BLUEZ.to_string(),
        path.to_string(),
        iface.to_string(),
    )
    .await
    .map_err(|e| format!("proxy on {path}: {e}"))
}

async fn managed_objects(conn: &zbus::Connection) -> Result<ManagedObjects, String> {
    let om = proxy_result(conn, "/", OM_IFACE).await?;
    let reply = om
        .call_method("GetManagedObjects", &())
        .await
        .map_err(|e| format!("GetManagedObjects: {e}"))?;
    reply
        .body()
        .deserialize()
        .map_err(|e| format!("decode managed objects: {e}"))
}

fn device_paths(objects: &ManagedObjects) -> Vec<String> {
    let mut paths: Vec<String> = objects
        .keys()
        .filter_map(|p| {
            let s = p.as_str();
            s.starts_with("/org/bluez/hci0/dev_").then(|| s.to_string())
        })
        .collect();
    paths.sort();
    paths.dedup();
    paths
}

async fn cmd_devices(conn: &zbus::Connection) -> Result<(), String> {
    let ap = proxy_result(conn, ADAPTER_PATH, ADAPTER_IFACE).await?;
    println!("adapter hci0:");
    let adapter_props: Vec<(&str, Result<String, String>)> = vec![
        (
            "Powered",
            ap.get_property::<bool>("Powered")
                .await
                .map(|b| b.to_string())
                .map_err(|e| e.to_string()),
        ),
        (
            "Discoverable",
            ap.get_property::<bool>("Discoverable")
                .await
                .map(|b| b.to_string())
                .map_err(|e| e.to_string()),
        ),
        (
            "Pairable",
            ap.get_property::<bool>("Pairable")
                .await
                .map(|b| b.to_string())
                .map_err(|e| e.to_string()),
        ),
        (
            "Discovering",
            ap.get_property::<bool>("Discovering")
                .await
                .map(|b| b.to_string())
                .map_err(|e| e.to_string()),
        ),
        (
            "Name",
            ap.get_property::<String>("Name")
                .await
                .map_err(|e| e.to_string()),
        ),
        (
            "Address",
            ap.get_property::<String>("Address")
                .await
                .map_err(|e| e.to_string()),
        ),
    ];
    for (k, v) in adapter_props {
        match v {
            Ok(val) => println!("  {k}: {val}"),
            Err(e) => println!("  {k}: ? ({e})"),
        }
    }
    let objects = managed_objects(conn).await?;
    let paths = device_paths(&objects);
    if paths.is_empty() {
        println!("  (no devices known — run `scan on` to discover)");
        return Ok(());
    }
    for path in paths {
        let dp = proxy_result(conn, &path, DEVICE_IFACE).await?;
        let name = dp.get_property::<String>("Name").await.unwrap_or_default();
        let alias = dp.get_property::<String>("Alias").await.unwrap_or_default();
        let addr = dp
            .get_property::<String>("Address")
            .await
            .unwrap_or_default();
        let connected = dp.get_property::<bool>("Connected").await.unwrap_or(false);
        let paired = dp.get_property::<bool>("Paired").await.unwrap_or(false);
        let label = if alias.is_empty() { name } else { alias };
        println!("  {label} [{addr}] connected={connected} paired={paired}");
    }
    Ok(())
}

fn mac_matches(path: &str, query: &str) -> bool {
    let norm = query.replace([':', '-'], "_");
    path == format!("/org/bluez/hci0/dev_{norm}")
}

/// Resolve a device arg (MAC or name/alias substring) to its object path.
async fn resolve_device(conn: &zbus::Connection, query: &str) -> Result<String, String> {
    let objects = managed_objects(conn).await?;
    let paths = device_paths(&objects);
    let q = query.to_lowercase();
    let mut matches: Vec<String> = Vec::new();
    for path in &paths {
        if mac_matches(path, query) {
            matches.push(path.clone());
            continue;
        }
        if let Ok(dp) = proxy_result(conn, path, DEVICE_IFACE).await {
            let name = dp
                .get_property::<String>("Name")
                .await
                .unwrap_or_default()
                .to_lowercase();
            let alias = dp
                .get_property::<String>("Alias")
                .await
                .unwrap_or_default()
                .to_lowercase();
            if name.contains(&q) || alias.contains(&q) {
                matches.push(path.clone());
            }
        }
    }
    match matches.len() {
        0 => Err(format!("no device matching '{query}'")),
        1 => Ok(matches.remove(0)),
        n => Err(format!("'{query}' matches {n} devices — be more specific")),
    }
}

async fn device_op(
    conn: &zbus::Connection,
    device_arg: &str,
    method: &str,
    past: &str,
) -> Result<(), String> {
    let path = resolve_device(conn, device_arg).await?;
    let dp = proxy_result(conn, &path, DEVICE_IFACE).await?;
    dp.call_method(method, &())
        .await
        .map_err(|e| format!("{method} failed: {e}"))?;
    println!("{past} {device_arg}");
    Ok(())
}

async fn cmd_info(conn: &zbus::Connection, device_arg: &str) -> Result<(), String> {
    let path = resolve_device(conn, device_arg).await?;
    let dp = proxy_result(conn, &path, DEVICE_IFACE).await?;
    println!("{path}:");
    for (k, v) in [
        (
            "Name",
            dp.get_property::<String>("Name")
                .await
                .map_err(|e| e.to_string()),
        ),
        (
            "Alias",
            dp.get_property::<String>("Alias")
                .await
                .map_err(|e| e.to_string()),
        ),
        (
            "Address",
            dp.get_property::<String>("Address")
                .await
                .map_err(|e| e.to_string()),
        ),
        (
            "AddressType",
            dp.get_property::<String>("AddressType")
                .await
                .map_err(|e| e.to_string()),
        ),
        (
            "Icon",
            dp.get_property::<String>("Icon")
                .await
                .map_err(|e| e.to_string()),
        ),
        (
            "Paired",
            dp.get_property::<bool>("Paired")
                .await
                .map(|b| b.to_string())
                .map_err(|e| e.to_string()),
        ),
        (
            "Trusted",
            dp.get_property::<bool>("Trusted")
                .await
                .map(|b| b.to_string())
                .map_err(|e| e.to_string()),
        ),
        (
            "Connected",
            dp.get_property::<bool>("Connected")
                .await
                .map(|b| b.to_string())
                .map_err(|e| e.to_string()),
        ),
        (
            "RSSI",
            dp.get_property::<i16>("RSSI")
                .await
                .map(|n| n.to_string())
                .map_err(|e| e.to_string()),
        ),
        (
            "TxPower",
            dp.get_property::<i16>("TxPower")
                .await
                .map(|n| n.to_string())
                .map_err(|e| e.to_string()),
        ),
    ] {
        match v {
            Ok(val) => println!("  {k}: {val}"),
            Err(e) => println!("  {k}: ? ({e})"),
        }
    }
    if let Ok(uuids) = dp.get_property::<Vec<String>>("UUIDs").await {
        println!("  UUIDs: {}", uuids.join(", "));
    }
    Ok(())
}

fn on_off(arg: &str, cmd: &str) -> Result<bool, String> {
    match arg {
        "on" => Ok(true),
        "off" => Ok(false),
        other => Err(format!("{cmd} expects on|off, got '{other}'")),
    }
}

async fn run_async(conn: &zbus::Connection, cmd: &str, rest: &[String]) -> Result<(), String> {
    match cmd {
        "devices" => cmd_devices(conn).await,
        "info" => {
            let d = rest.first().ok_or("info requires <device>")?;
            cmd_info(conn, d).await
        }
        "power" => {
            let a = rest.first().ok_or("power requires on|off|toggle")?;
            let ap = proxy_result(conn, ADAPTER_PATH, ADAPTER_IFACE).await?;
            let on = match a.as_str() {
                "toggle" => !ap.get_property::<bool>("Powered").await.unwrap_or(false),
                _ => on_off(a, "power")?,
            };
            ap.set_property("Powered", on)
                .await
                .map_err(|e| format!("Set Powered failed: {e}"))?;
            println!("power {}", if on { "on" } else { "off" });
            Ok(())
        }
        "pairable" | "discoverable" => {
            let a = rest
                .first()
                .ok_or_else(|| format!("{cmd} requires on|off"))?;
            let prop = if cmd == "pairable" {
                "Pairable"
            } else {
                "Discoverable"
            };
            let ap = proxy_result(conn, ADAPTER_PATH, ADAPTER_IFACE).await?;
            ap.set_property(prop, on_off(a, cmd)?)
                .await
                .map_err(|e| format!("Set {prop} failed: {e}"))?;
            println!("{cmd} {a}");
            Ok(())
        }
        "scan" => {
            let a = rest.first().ok_or("scan requires on|off")?;
            let ap = proxy_result(conn, ADAPTER_PATH, ADAPTER_IFACE).await?;
            let method = if on_off(a, "scan")? {
                "StartDiscovery"
            } else {
                "StopDiscovery"
            };
            ap.call_method(method, &())
                .await
                .map_err(|e| format!("{method} failed: {e}"))?;
            println!("scan {a}");
            Ok(())
        }
        "pair" => {
            let d = rest.first().ok_or("pair requires <device>")?;
            device_op(conn, d, "Pair", "paired").await
        }
        "connect" => {
            let d = rest.first().ok_or("connect requires <device>")?;
            device_op(conn, d, "Connect", "connected").await
        }
        "disconnect" => {
            let d = rest.first().ok_or("disconnect requires <device>")?;
            device_op(conn, d, "Disconnect", "disconnected").await
        }
        "remove" => {
            let d = rest.first().ok_or("remove requires <device>")?;
            let path = resolve_device(conn, d).await?;
            let op = ObjectPath::try_from(path.as_str()).map_err(|e| e.to_string())?;
            let ap = proxy_result(conn, ADAPTER_PATH, ADAPTER_IFACE).await?;
            ap.call_method("RemoveDevice", &(op,))
                .await
                .map_err(|e| format!("RemoveDevice failed: {e}"))?;
            println!("removed {d}");
            Ok(())
        }
        "--help" | "-h" | "help" => {
            print!("{USAGE}");
            Ok(())
        }
        "--version" | "-V" => {
            println!("{VERSION}");
            Ok(())
        }
        other => Err(format!("unknown command '{other}'\n\n{USAGE}")),
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let Some(cmd) = args.next() else {
        print!("{USAGE}");
        return Ok(());
    };
    let rest: Vec<String> = args.collect();
    if matches!(cmd.as_str(), "--help" | "-h" | "help" | "--version" | "-V") {
        return run_async_noop(&cmd);
    }
    let rt = runtime()?;
    let conn = rt
        .block_on(zbus::Connection::system())
        .map_err(|e| format!("cannot connect to system bus: {e}"))?;
    rt.block_on(run_async(&conn, &cmd, &rest))
}

fn run_async_noop(cmd: &str) -> Result<(), String> {
    match cmd {
        "--version" | "-V" => println!("{VERSION}"),
        _ => print!("{USAGE}"),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("sigmaos-bluetooth: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_matches_normalizes_separators() {
        let path = "/org/bluez/hci0/dev_11_22_33_44_55_66";
        assert!(mac_matches(path, "11:22:33:44:55:66"));
        assert!(mac_matches(path, "11-22-33-44-55-66"));
        assert!(!mac_matches(path, "aa:bb:cc:dd:ee:ff"));
    }

    #[test]
    fn device_paths_filters_bluez_devices() {
        let mut objects = ManagedObjects::new();
        for p in [
            "/org/bluez/hci0/dev_11_22_33_44_55_66",
            "/org/bluez/hci0",
            "/org/freedesktop/UPower",
        ] {
            objects.insert(OwnedObjectPath::try_from(p).unwrap(), HashMap::new());
        }
        assert_eq!(
            device_paths(&objects),
            vec!["/org/bluez/hci0/dev_11_22_33_44_55_66".to_string()]
        );
    }

    #[test]
    fn on_off_parses_and_rejects() {
        assert_eq!(on_off("on", "x"), Ok(true));
        assert_eq!(on_off("off", "x"), Ok(false));
        assert!(on_off("maybe", "x").is_err());
    }

    #[test]
    fn usage_lists_commands() {
        for cmd in [
            "devices",
            "info",
            "power",
            "pairable",
            "discoverable",
            "scan",
            "pair",
            "connect",
            "disconnect",
            "remove",
        ] {
            assert!(USAGE.contains(cmd), "USAGE missing {cmd}");
        }
    }
}
