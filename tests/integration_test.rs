// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_bluetooth::{BluetoothDevice, DeviceKind, DeviceState};

#[test]
fn bluetooth_device_display_and_state_label() {
    // Arrange
    let dev = BluetoothDevice::new("AA:BB:CC:DD:EE:FF", "SigmaHeadset", DeviceKind::Classic);

    // Act & Assert
    assert_eq!(dev.display_name(), "SigmaHeadset");
    assert!(!DeviceState::Discovered.label().is_empty());
}
