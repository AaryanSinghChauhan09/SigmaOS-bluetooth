//! SigmaOS bluetooth manager.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum BluetoothError { InvalidDevice(String), }
impl fmt::Display for BluetoothError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::InvalidDevice(e) => write!(f, "invalid device: {e}"), }
    }
}
impl std::error::Error for BluetoothError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BluetoothDevice { pub id: String, pub name: String, pub mac: String, pub paired: bool }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BluetoothConfig { pub enabled: bool, pub devices: BTreeMap<String, BluetoothDevice> }

impl BluetoothConfig {
    pub fn new() -> Self { Self { enabled: true, devices: BTreeMap::new() } }
    pub fn add_device(&mut self, device: BluetoothDevice) -> Result<(), BluetoothError> {
        if device.name.is_empty() || device.mac.is_empty() { return Err(BluetoothError::InvalidDevice("name or mac empty".into())); }
        self.devices.insert(device.id.clone(), device);
        Ok(())
    }
    pub fn list_devices(&self) -> Vec<&BluetoothDevice> { self.devices.values().collect() }
    pub fn to_json(&self) -> Result<String, serde_json::Error> { serde_json::to_string_pretty(self) }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> { serde_json::from_str(s) }
}

#[cfg(test)]
mod tests { use super::*; #[test] fn test_add_device() { let mut cfg = BluetoothConfig::new(); cfg.add_device(BluetoothDevice { id: "1".to_string(), name: "Keyboard".to_string(), mac: "AA:BB:CC:DD:EE:FF".to_string(), paired: true }).unwrap(); assert_eq!(cfg.list_devices().len(), 1); } }
