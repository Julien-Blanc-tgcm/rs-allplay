// SPDX-License-Identifier: BSL-1.0
//! Constantes des interfaces et objets AllPlay.

/// Chemin de l'objet regroupant le lecteur, les zones, le MCU et le volume.
pub const MEDIA_PLAYER_PATH: &str = "/net/allplay/MediaPlayer";
/// Port de session du service média AllPlay.
pub const MEDIA_PLAYER_PORT: u16 = 1;
/// Préfixe des noms de service AllPlay (suffixé par l'identifiant du device).
pub const MEDIA_PLAYER_SERVICE: &str = "net.allplay.MediaPlayer";

/// Chemin de l'objet de mise à jour du firmware.
pub const FIRMWARE_PATH: &str = "/net/allplay/Firmware";
/// Port de session du endpoint système (firmware, MCU, Bluetooth).
pub const MCU_SYSTEM_PORT: u16 = 1000;
/// Chemin de l'objet de contrôle du système MCU.
pub const MCU_SYSTEM_PATH: &str = "/net/allplay/mcu_system";

/// Interface de contrôle de la lecture.
pub const MEDIA_PLAYER_INTERFACE: &str = "net.allplay.MediaPlayer";
/// Interface de gestion des zones multi-room.
pub const ZONE_MANAGER_INTERFACE: &str = "net.allplay.ZoneManager";
/// Interface du media control unit.
pub const MCU_INTERFACE: &str = "net.allplay.MCU";
/// Interface de volume standard AllJoyn.
pub const VOLUME_INTERFACE: &str = "org.alljoyn.Control.Volume";
/// Interface de mise à jour du firmware.
pub const FIRMWARE_INTERFACE: &str = "net.allplay.Firmware";
/// Interface de contrôle du système MCU.
pub const MCU_SYSTEM_INTERFACE: &str = "net.allplay.mcu_system";
/// Interface de contrôle Bluetooth du système MCU.
pub const BLUETOOTH_CONTROL_INTERFACE: &str = "net.allplay.mcu_system.Bluetooth.Control";
