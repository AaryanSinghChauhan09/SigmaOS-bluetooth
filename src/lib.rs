//! SigmaOS bluetooth manager for device pairing and connection management.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur in bluetooth operations.
#[derive(Debug, Error)]
pub enum BluetoothError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Device not found: {0}")]
    DeviceNotFound(String),
    #[error("Invalid device: {0}")]
    InvalidDevice(String),
    #[error("Invalid MAC address: {0}")]
    InvalidMac(String),
}

/// Bluetooth device type.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DeviceType {
    Keyboard,
    Mouse,
    Headset,
    Speaker,
    Phone,
    Tablet,
    Computer,
    IoT,
    Custom(String),
}

impl DeviceType {
    /// Returns the device type string.
    pub fn as_str(&self) -> &str {
        match self {
            DeviceType::Keyboard => "keyboard",
            DeviceType::Mouse => "mouse",
            DeviceType::Headset => "headset",
            DeviceType::Speaker => "speaker",
            DeviceType::Phone => "phone",
            DeviceType::Tablet => "tablet",
            DeviceType::Computer => "computer",
            DeviceType::IoT => "iot",
            DeviceType::Custom(s) => s.as_str(),
        }
    }

    /// Parses a device type from string.
    pub fn parse(s: &str) -> Self {
        match s {
            "keyboard" => DeviceType::Keyboard,
            "mouse" => DeviceType::Mouse,
            "headset" => DeviceType::Headset,
            "speaker" => DeviceType::Speaker,
            "phone" => DeviceType::Phone,
            "tablet" => DeviceType::Tablet,
            "computer" => DeviceType::Computer,
            "iot" => DeviceType::IoT,
            _ => DeviceType::Custom(s.to_string()),
        }
    }
}

impl PartialEq for DeviceType {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (DeviceType::Keyboard, DeviceType::Keyboard) => true,
            (DeviceType::Mouse, DeviceType::Mouse) => true,
            (DeviceType::Headset, DeviceType::Headset) => true,
            (DeviceType::Speaker, DeviceType::Speaker) => true,
            (DeviceType::Phone, DeviceType::Phone) => true,
            (DeviceType::Tablet, DeviceType::Tablet) => true,
            (DeviceType::Computer, DeviceType::Computer) => true,
            (DeviceType::IoT, DeviceType::IoT) => true,
            (DeviceType::Custom(a), DeviceType::Custom(b)) => a == b,
            _ => false,
        }
    }
}

/// Bluetooth connection status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ConnectionStatus {
    Disconnected,
    Connecting,
    Connected,
    Disconnecting,
    Pairing,
    Paired,
}

/// Bluetooth device.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BluetoothDevice {
    pub id: String,
    pub name: String,
    pub mac: String,
    pub device_type: DeviceType,
    pub paired: bool,
    pub trusted: bool,
    pub connected: bool,
    pub status: ConnectionStatus,
    pub battery_level: Option<u8>,
    pub rssi: Option<i16>,
    pub created_at: DateTime<Utc>,
    pub last_connected: Option<DateTime<Utc>>,
    pub last_seen: Option<DateTime<Utc>>,
}

impl BluetoothDevice {
    /// Creates a new bluetooth device.
    pub fn new(name: String, mac: String, device_type: DeviceType) -> Result<Self, BluetoothError> {
        if name.is_empty() {
            return Err(BluetoothError::InvalidDevice("name cannot be empty".into()));
        }
        if !Self::is_valid_mac(&mac) {
            return Err(BluetoothError::InvalidMac(mac));
        }

        Ok(Self {
            id: format!(
                "bt-{}-{}",
                Utc::now().timestamp(),
                Utc::now().timestamp_subsec_nanos()
            ),
            name,
            mac,
            device_type,
            paired: false,
            trusted: false,
            connected: false,
            status: ConnectionStatus::Disconnected,
            battery_level: None,
            rssi: None,
            created_at: Utc::now(),
            last_connected: None,
            last_seen: None,
        })
    }

    /// Validates MAC address format.
    fn is_valid_mac(mac: &str) -> bool {
        let parts: Vec<&str> = mac.split(':').collect();
        parts.len() == 6
            && parts
                .iter()
                .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit()))
    }

    /// Pairs the device.
    pub fn pair(&mut self) {
        self.paired = true;
        self.status = ConnectionStatus::Paired;
    }

    /// Unpairs the device.
    pub fn unpair(&mut self) {
        self.paired = false;
        self.trusted = false;
        self.connected = false;
        self.status = ConnectionStatus::Disconnected;
    }

    /// Connects the device.
    pub fn connect(&mut self) {
        self.connected = true;
        self.status = ConnectionStatus::Connected;
        self.last_connected = Some(Utc::now());
    }

    /// Disconnects the device.
    pub fn disconnect(&mut self) {
        self.connected = false;
        self.status = ConnectionStatus::Disconnected;
    }

    /// Sets the device as trusted.
    pub fn set_trusted(&mut self, trusted: bool) {
        self.trusted = trusted;
    }

    /// Sets the battery level.
    pub fn set_battery_level(&mut self, level: u8) {
        self.battery_level = Some(level.min(100));
    }

    /// Sets the RSSI value.
    pub fn set_rssi(&mut self, rssi: i16) {
        self.rssi = Some(rssi);
    }

    /// Updates the last seen time.
    pub fn update_last_seen(&mut self) {
        self.last_seen = Some(Utc::now());
    }

    /// Checks if device is connected.
    pub fn is_connected(&self) -> bool {
        self.connected && self.status == ConnectionStatus::Connected
    }

    /// Checks if device is paired.
    pub fn is_paired(&self) -> bool {
        self.paired
    }
}

/// Bluetooth configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BluetoothConfig {
    pub enabled: bool,
    pub discoverable: bool,
    pub pairable: bool,
    pub devices: HashMap<String, BluetoothDevice>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl BluetoothConfig {
    /// Creates a new bluetooth configuration.
    pub fn new() -> Self {
        let now = Utc::now();
        Self {
            enabled: true,
            discoverable: true,
            pairable: true,
            devices: HashMap::new(),
            created_at: now,
            updated_at: now,
        }
    }

    /// Adds a device to the configuration.
    pub fn add_device(&mut self, device: BluetoothDevice) -> Result<(), BluetoothError> {
        if device.name.is_empty() || device.mac.is_empty() {
            return Err(BluetoothError::InvalidDevice("name or mac empty".into()));
        }
        self.devices.insert(device.id.clone(), device);
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Removes a device from the configuration.
    pub fn remove_device(&mut self, id: &str) -> Result<bool, BluetoothError> {
        let removed = self.devices.remove(id).is_some();
        if removed {
            self.updated_at = Utc::now();
        }
        Ok(removed)
    }

    /// Gets a device by ID.
    pub fn get_device(&self, id: &str) -> Option<&BluetoothDevice> {
        self.devices.get(id)
    }

    /// Gets a mutable device by ID.
    pub fn get_device_mut(&mut self, id: &str) -> Option<&mut BluetoothDevice> {
        self.devices.get_mut(id)
    }

    /// Finds a device by MAC address.
    pub fn find_device_by_mac(&self, mac: &str) -> Option<&BluetoothDevice> {
        self.devices.values().find(|d| d.mac == mac)
    }

    /// Lists all devices.
    pub fn list_devices(&self) -> Vec<&BluetoothDevice> {
        self.devices.values().collect()
    }

    /// Lists paired devices.
    pub fn list_paired_devices(&self) -> Vec<&BluetoothDevice> {
        self.devices.values().filter(|d| d.paired).collect()
    }

    /// Lists connected devices.
    pub fn list_connected_devices(&self) -> Vec<&BluetoothDevice> {
        self.devices.values().filter(|d| d.is_connected()).collect()
    }

    /// Lists devices by type.
    pub fn list_devices_by_type(&self, device_type: &DeviceType) -> Vec<&BluetoothDevice> {
        self.devices
            .values()
            .filter(|d| &d.device_type == device_type)
            .collect()
    }

    /// Enables bluetooth.
    pub fn enable(&mut self) {
        self.enabled = true;
        self.updated_at = Utc::now();
    }

    /// Disables bluetooth.
    pub fn disable(&mut self) {
        self.enabled = false;
        self.updated_at = Utc::now();
    }

    /// Enables discoverable mode.
    pub fn enable_discoverable(&mut self) {
        self.discoverable = true;
        self.updated_at = Utc::now();
    }

    /// Disables discoverable mode.
    pub fn disable_discoverable(&mut self) {
        self.discoverable = false;
        self.updated_at = Utc::now();
    }

    /// Enables pairable mode.
    pub fn enable_pairable(&mut self) {
        self.pairable = true;
        self.updated_at = Utc::now();
    }

    /// Disables pairable mode.
    pub fn disable_pairable(&mut self) {
        self.pairable = false;
        self.updated_at = Utc::now();
    }
}

impl Default for BluetoothConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Bluetooth manager.
pub struct BluetoothManager {
    pub config: BluetoothConfig,
    pub config_path: PathBuf,
}

impl BluetoothManager {
    /// Creates a new bluetooth manager.
    pub fn new(config_path: PathBuf) -> Result<Self, BluetoothError> {
        let config = if config_path.exists() {
            let content = fs::read_to_string(&config_path)?;
            serde_json::from_str(&content)?
        } else {
            BluetoothConfig::new()
        };

        Ok(Self {
            config,
            config_path,
        })
    }

    /// Saves the current configuration.
    pub fn save(&self) -> Result<(), BluetoothError> {
        if let Some(parent) = self.config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.config)?;
        fs::write(&self.config_path, json)?;
        Ok(())
    }

    /// Adds a device.
    pub fn add_device(&mut self, device: BluetoothDevice) -> Result<(), BluetoothError> {
        self.config.add_device(device)
    }

    /// Removes a device.
    pub fn remove_device(&mut self, id: &str) -> Result<bool, BluetoothError> {
        self.config.remove_device(id)
    }

    /// Pairs a device.
    pub fn pair_device(&mut self, id: &str) -> Result<bool, BluetoothError> {
        if let Some(device) = self.config.get_device_mut(id) {
            device.pair();
            self.config.updated_at = Utc::now();
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Unpairs a device.
    pub fn unpair_device(&mut self, id: &str) -> Result<bool, BluetoothError> {
        if let Some(device) = self.config.get_device_mut(id) {
            device.unpair();
            self.config.updated_at = Utc::now();
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Connects a device.
    pub fn connect_device(&mut self, id: &str) -> Result<bool, BluetoothError> {
        if let Some(device) = self.config.get_device_mut(id) {
            device.connect();
            self.config.updated_at = Utc::now();
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Disconnects a device.
    pub fn disconnect_device(&mut self, id: &str) -> Result<bool, BluetoothError> {
        if let Some(device) = self.config.get_device_mut(id) {
            device.disconnect();
            self.config.updated_at = Utc::now();
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Lists all devices.
    pub fn list_devices(&self) -> Vec<&BluetoothDevice> {
        self.config.list_devices()
    }

    /// Lists paired devices.
    pub fn list_paired_devices(&self) -> Vec<&BluetoothDevice> {
        self.config.list_paired_devices()
    }

    /// Lists connected devices.
    pub fn list_connected_devices(&self) -> Vec<&BluetoothDevice> {
        self.config.list_connected_devices()
    }

    /// Enables bluetooth.
    pub fn enable(&mut self) {
        self.config.enable();
    }

    /// Disables bluetooth.
    pub fn disable(&mut self) {
        self.config.disable();
    }

    /// Enables discoverable mode.
    pub fn enable_discoverable(&mut self) {
        self.config.enable_discoverable();
    }

    /// Disables discoverable mode.
    pub fn disable_discoverable(&mut self) {
        self.config.disable_discoverable();
    }

    /// Enables pairable mode.
    pub fn enable_pairable(&mut self) {
        self.config.enable_pairable();
    }

    /// Disables pairable mode.
    pub fn disable_pairable(&mut self) {
        self.config.disable_pairable();
    }

    /// Checks if bluetooth is enabled.
    pub fn is_enabled(&self) -> bool {
        self.config.enabled
    }

    /// Checks if discoverable mode is enabled.
    pub fn is_discoverable(&self) -> bool {
        self.config.discoverable
    }

    /// Checks if pairable mode is enabled.
    pub fn is_pairable(&self) -> bool {
        self.config.pairable
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_device_type_parsing() {
        assert_eq!(DeviceType::parse("keyboard"), DeviceType::Keyboard);
        assert_eq!(DeviceType::parse("mouse"), DeviceType::Mouse);
        assert_eq!(
            DeviceType::parse("_custom._device"),
            DeviceType::Custom("_custom._device".to_string())
        );
    }

    #[test]
    fn test_bluetooth_device_creation() {
        let device = BluetoothDevice::new(
            "My Keyboard".to_string(),
            "AA:BB:CC:DD:EE:FF".to_string(),
            DeviceType::Keyboard,
        )
        .unwrap();
        assert_eq!(device.name, "My Keyboard");
        assert_eq!(device.mac, "AA:BB:CC:DD:EE:FF");
        assert_eq!(device.device_type, DeviceType::Keyboard);
        assert!(!device.paired);
        assert!(!device.connected);
    }

    #[test]
    fn test_bluetooth_device_validation() {
        // Empty name should fail
        assert!(BluetoothDevice::new(
            "".to_string(),
            "AA:BB:CC:DD:EE:FF".to_string(),
            DeviceType::Keyboard,
        )
        .is_err());

        // Invalid MAC should fail
        assert!(BluetoothDevice::new(
            "My Keyboard".to_string(),
            "invalid-mac".to_string(),
            DeviceType::Keyboard,
        )
        .is_err());
    }

    #[test]
    fn test_bluetooth_device_pair_connect() {
        let mut device = BluetoothDevice::new(
            "My Keyboard".to_string(),
            "AA:BB:CC:DD:EE:FF".to_string(),
            DeviceType::Keyboard,
        )
        .unwrap();

        device.pair();
        assert!(device.paired);
        assert_eq!(device.status, ConnectionStatus::Paired);

        device.connect();
        assert!(device.connected);
        assert!(device.is_connected());
        assert_eq!(device.status, ConnectionStatus::Connected);

        device.disconnect();
        assert!(!device.connected);
        assert!(!device.is_connected());
        assert_eq!(device.status, ConnectionStatus::Disconnected);

        device.unpair();
        assert!(!device.paired);
        assert!(!device.trusted);
    }

    #[test]
    fn test_bluetooth_config_creation() {
        let config = BluetoothConfig::new();
        assert!(config.enabled);
        assert!(config.discoverable);
        assert!(config.pairable);
        assert_eq!(config.devices.len(), 0);
    }

    #[test]
    fn test_add_device() {
        let mut config = BluetoothConfig::new();
        let device = BluetoothDevice::new(
            "My Keyboard".to_string(),
            "AA:BB:CC:DD:EE:FF".to_string(),
            DeviceType::Keyboard,
        )
        .unwrap();
        let device_id = device.id.clone();
        config.add_device(device).unwrap();

        assert_eq!(config.devices.len(), 1);
        assert!(config.get_device(&device_id).is_some());
    }

    #[test]
    fn test_list_devices_by_type() {
        let mut config = BluetoothConfig::new();
        config
            .add_device(
                BluetoothDevice::new(
                    "Keyboard".to_string(),
                    "AA:BB:CC:DD:EE:01".to_string(),
                    DeviceType::Keyboard,
                )
                .unwrap(),
            )
            .unwrap();
        config
            .add_device(
                BluetoothDevice::new(
                    "Mouse".to_string(),
                    "AA:BB:CC:DD:EE:02".to_string(),
                    DeviceType::Mouse,
                )
                .unwrap(),
            )
            .unwrap();
        config
            .add_device(
                BluetoothDevice::new(
                    "Headset".to_string(),
                    "AA:BB:CC:DD:EE:03".to_string(),
                    DeviceType::Headset,
                )
                .unwrap(),
            )
            .unwrap();

        let keyboards = config.list_devices_by_type(&DeviceType::Keyboard);
        assert_eq!(keyboards.len(), 1);
        assert_eq!(keyboards[0].name, "Keyboard");

        let mice = config.list_devices_by_type(&DeviceType::Mouse);
        assert_eq!(mice.len(), 1);
        assert_eq!(mice[0].name, "Mouse");
    }

    #[test]
    fn test_bluetooth_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("bluetooth.json");
        let manager = BluetoothManager::new(config_path).unwrap();
        assert_eq!(manager.config.devices.len(), 0);
        assert!(manager.is_enabled());
    }

    #[test]
    fn test_pair_connect_device() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("bluetooth.json");
        let mut manager = BluetoothManager::new(config_path).unwrap();

        let device = BluetoothDevice::new(
            "My Keyboard".to_string(),
            "AA:BB:CC:DD:EE:FF".to_string(),
            DeviceType::Keyboard,
        )
        .unwrap();
        let device_id = device.id.clone();
        manager.add_device(device).unwrap();

        let paired = manager.pair_device(&device_id).unwrap();
        assert!(paired);
        assert!(manager.config.get_device(&device_id).unwrap().paired);

        let connected = manager.connect_device(&device_id).unwrap();
        assert!(connected);
        assert!(manager
            .config
            .get_device(&device_id)
            .unwrap()
            .is_connected());

        let disconnected = manager.disconnect_device(&device_id).unwrap();
        assert!(disconnected);
        assert!(!manager
            .config
            .get_device(&device_id)
            .unwrap()
            .is_connected());
    }

    #[test]
    fn test_enable_disable() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("bluetooth.json");
        let mut manager = BluetoothManager::new(config_path).unwrap();

        manager.disable();
        assert!(!manager.is_enabled());

        manager.enable();
        assert!(manager.is_enabled());

        manager.disable_discoverable();
        assert!(!manager.is_discoverable());

        manager.enable_discoverable();
        assert!(manager.is_discoverable());

        manager.disable_pairable();
        assert!(!manager.is_pairable());

        manager.enable_pairable();
        assert!(manager.is_pairable());
    }
}

// Additional engine modules
pub mod sigmabluetooth;
