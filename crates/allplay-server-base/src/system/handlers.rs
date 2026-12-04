// SPDX-License-Identifier: BSL-1.0
//! Traits de logique applicative de l'endpoint système.

use allplay_client_base::types::{
    BatteryState, BluetoothState, FirmwareUpdateStatus, NetworkInfo, NetworkInfoEntry,
};

use crate::{HandlerResult, ServiceError};

/// Logique applicative de `net.allplay.Firmware`.
pub trait FirmwareHandler {
    /// `Check` : vérifie la disponibilité d'une mise à jour.
    async fn check(&self) -> HandlerResult<(bool, String, String)> {
        Err(ServiceError::not_supported("Firmware.Check"))
    }

    /// `ClearUpdateStatus` : efface l'état de mise à jour.
    async fn clear_update_status(&self) -> HandlerResult<()> {
        Err(ServiceError::not_supported("Firmware.ClearUpdateStatus"))
    }

    /// `SetMcuVersion` : définit la version du MCU et un éventuel redémarrage.
    async fn set_mcu_version(&self, version: String, reboot: i32) -> HandlerResult<()> {
        let _ = (version, reboot);
        Err(ServiceError::not_supported("Firmware.SetMcuVersion"))
    }

    /// `Update` : lance une mise à jour (méthode sans réponse).
    async fn update(&self) -> HandlerResult<()> {
        Err(ServiceError::not_supported("Firmware.Update"))
    }

    /// `UpdateFromURL` : lance une mise à jour depuis une URL (sans réponse).
    async fn update_from_url(&self, url: String) -> HandlerResult<()> {
        let _ = url;
        Err(ServiceError::not_supported("Firmware.UpdateFromURL"))
    }

    /// Propriété `AutoUpdate` (`b`, lecture/écriture).
    async fn auto_update(&self) -> HandlerResult<bool> {
        Err(ServiceError::not_supported("Firmware.AutoUpdate"))
    }

    /// Écrit la propriété `AutoUpdate`.
    async fn set_auto_update(&self, enabled: bool) -> HandlerResult<()> {
        let _ = enabled;
        Err(ServiceError::not_supported("Firmware.AutoUpdate"))
    }

    /// Propriété `CurrentVersion` (`s`, lecture seule).
    async fn current_version(&self) -> HandlerResult<String> {
        Err(ServiceError::not_supported("Firmware.CurrentVersion"))
    }

    /// Propriété `UpdateStatus` (`(idb)`, lecture seule).
    async fn update_status(&self) -> HandlerResult<FirmwareUpdateStatus> {
        Err(ServiceError::not_supported("Firmware.UpdateStatus"))
    }

    /// Propriété `Version` (`q`, lecture seule).
    async fn version(&self) -> HandlerResult<u16> {
        Err(ServiceError::not_supported("Firmware.Version"))
    }
}

/// Logique applicative de `net.allplay.mcu_system`.
pub trait McuSystemHandler {
    /// `ConnectWiFi` : configure la connexion Wi-Fi.
    async fn connect_wifi(&self, ssid: String, password: String) -> HandlerResult<()> {
        let _ = (ssid, password);
        Err(ServiceError::not_supported("McuSystem.ConnectWiFi"))
    }

    /// `DirectModeEnable` : active ou désactive le mode direct.
    async fn direct_mode_enable(&self, enable: bool) -> HandlerResult<()> {
        let _ = enable;
        Err(ServiceError::not_supported("McuSystem.DirectModeEnable"))
    }

    /// `RequestWps` : lance une association WPS.
    async fn request_wps(&self, wps_type: i32, pin: i32) -> HandlerResult<()> {
        let _ = (wps_type, pin);
        Err(ServiceError::not_supported("McuSystem.RequestWps"))
    }

    /// `ResetToFactory` : réinitialise l'appareil aux réglages d'usine.
    async fn reset_to_factory(&self, action: u32) -> HandlerResult<()> {
        let _ = action;
        Err(ServiceError::not_supported("McuSystem.ResetToFactory"))
    }

    /// `RunScript` : exécute un script et retourne son identifiant.
    async fn run_script(
        &self,
        script: String,
        stdout_max_len: u32,
        stderr_max_len: u32,
    ) -> HandlerResult<u32> {
        let _ = (script, stdout_max_len, stderr_max_len);
        Err(ServiceError::not_supported("McuSystem.RunScript"))
    }

    /// `SetBatteryState` : publie l'état de la batterie.
    async fn set_battery_state(
        &self,
        on_battery: bool,
        charge_level: u8,
        battery_life: i32,
        time_to_full_charge: i32,
    ) -> HandlerResult<()> {
        let _ = (on_battery, charge_level, battery_life, time_to_full_charge);
        Err(ServiceError::not_supported("McuSystem.SetBatteryState"))
    }

    /// `SetMcuIdle` : indique si le MCU est inactif.
    async fn set_mcu_idle(&self, is_idle: bool) -> HandlerResult<()> {
        let _ = is_idle;
        Err(ServiceError::not_supported("McuSystem.SetMcuIdle"))
    }

    /// `Shutdown` : éteint ou redémarre l'appareil.
    async fn shutdown(&self, restart: bool) -> HandlerResult<()> {
        let _ = restart;
        Err(ServiceError::not_supported("McuSystem.Shutdown"))
    }

    /// `StartSetup` : démarre la procédure d'installation.
    async fn start_setup(&self) -> HandlerResult<()> {
        Err(ServiceError::not_supported("McuSystem.StartSetup"))
    }

    /// `WiFiEnable` : active ou désactive le Wi-Fi.
    async fn wifi_enable(&self, enable: bool) -> HandlerResult<()> {
        let _ = enable;
        Err(ServiceError::not_supported("McuSystem.WiFiEnable"))
    }

    /// Propriété `BatteryState` (`(byii)`, lecture seule).
    async fn battery_state(&self) -> HandlerResult<BatteryState> {
        Err(ServiceError::not_supported("McuSystem.BatteryState"))
    }

    /// Propriété `FirmwareVersion` (`s`, lecture seule).
    async fn firmware_version(&self) -> HandlerResult<String> {
        Err(ServiceError::not_supported("McuSystem.FirmwareVersion"))
    }

    /// Propriété `IsPasswordSet` (`b`, lecture seule).
    async fn is_password_set(&self) -> HandlerResult<bool> {
        Err(ServiceError::not_supported("McuSystem.IsPasswordSet"))
    }

    /// Propriété `NetworkInfo` (`(iayayayaysy)`, lecture seule).
    async fn network_info(&self) -> HandlerResult<NetworkInfo> {
        Err(ServiceError::not_supported("McuSystem.NetworkInfo"))
    }

    /// Propriété `NetworkInfo2` (`a(iyayaysyi)`, lecture seule).
    async fn network_info2(&self) -> HandlerResult<Vec<NetworkInfoEntry>> {
        Err(ServiceError::not_supported("McuSystem.NetworkInfo2"))
    }

    /// Propriété `RSSI` (`ai`, lecture seule).
    async fn rssi(&self) -> HandlerResult<Vec<i32>> {
        Err(ServiceError::not_supported("McuSystem.RSSI"))
    }

    /// Propriété `ResamplingMode` (`i`, lecture/écriture).
    async fn resampling_mode(&self) -> HandlerResult<i32> {
        Err(ServiceError::not_supported("McuSystem.ResamplingMode"))
    }

    /// Écrit la propriété `ResamplingMode`.
    async fn set_resampling_mode(&self, mode: i32) -> HandlerResult<()> {
        let _ = mode;
        Err(ServiceError::not_supported("McuSystem.ResamplingMode"))
    }

    /// Propriété `SystemMode` (`i`, lecture seule).
    async fn system_mode(&self) -> HandlerResult<i32> {
        Err(ServiceError::not_supported("McuSystem.SystemMode"))
    }

    /// Propriété `Version` (`q`, lecture seule).
    async fn version(&self) -> HandlerResult<u16> {
        Err(ServiceError::not_supported("McuSystem.Version"))
    }
}

/// Logique applicative de `net.allplay.mcu_system.Bluetooth.Control`.
pub trait BluetoothControlHandler {
    /// Propriété `Enabled` (`b`, lecture/écriture).
    async fn enabled(&self) -> HandlerResult<bool> {
        Err(ServiceError::not_supported("BluetoothControl.Enabled"))
    }

    /// Écrit la propriété `Enabled`.
    async fn set_enabled(&self, enabled: bool) -> HandlerResult<()> {
        let _ = enabled;
        Err(ServiceError::not_supported("BluetoothControl.Enabled"))
    }

    /// Propriété `Pairable` (`b`, lecture/écriture).
    async fn pairable(&self) -> HandlerResult<bool> {
        Err(ServiceError::not_supported("BluetoothControl.Pairable"))
    }

    /// Écrit la propriété `Pairable`.
    async fn set_pairable(&self, pairable: bool) -> HandlerResult<()> {
        let _ = pairable;
        Err(ServiceError::not_supported("BluetoothControl.Pairable"))
    }

    /// Propriété `State` (`(uu)`, lecture seule).
    async fn state(&self) -> HandlerResult<BluetoothState> {
        Err(ServiceError::not_supported("BluetoothControl.State"))
    }

    /// Propriété `Version` (`q`, lecture seule).
    async fn version(&self) -> HandlerResult<u16> {
        Err(ServiceError::not_supported("BluetoothControl.Version"))
    }
}
