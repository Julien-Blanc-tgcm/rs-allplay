// SPDX-License-Identifier: BSL-1.0
//! Client de l'interface `net.allplay.mcu_system`.

use alljoyn::{alljoyn_client, alljoyn_client_impl, AllJoynValue, BusAttachment, BusError, Signal};

use crate::{
    constants::MCU_SYSTEM_INTERFACE,
    property,
    types::{BatteryState, NetworkInfo, NetworkInfoEntry},
};

/// Client de `net.allplay.mcu_system`.
#[alljoyn_client(name = "net.allplay.mcu_system", path = "/net/allplay/mcu_system")]
pub struct McuSystemClient;

#[alljoyn_client_impl]
impl McuSystemClient {
    /// Configure la connexion Wi-Fi.
    #[alljoyn_call(interface = "net.allplay.mcu_system", name = "ConnectWiFi")]
    pub async fn connect_wifi(&self, ssid: String, password: String) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Active ou désactive le mode direct.
    #[alljoyn_call(interface = "net.allplay.mcu_system", name = "DirectModeEnable")]
    pub async fn direct_mode_enable(&self, enable: bool) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Lance une association WPS.
    #[alljoyn_call(interface = "net.allplay.mcu_system", name = "RequestWps")]
    pub async fn request_wps(&self, wps_type: i32, pin: i32) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Réinitialise l'appareil aux réglages d'usine.
    #[alljoyn_call(interface = "net.allplay.mcu_system", name = "ResetToFactory")]
    pub async fn reset_to_factory(&self, action: u32) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Exécute un script et retourne son identifiant.
    #[alljoyn_call(interface = "net.allplay.mcu_system", name = "RunScript")]
    pub async fn run_script(
        &self,
        script: String,
        stdout_max_len: u32,
        stderr_max_len: u32,
    ) -> Result<u32, BusError> {
        unreachable!("généré par la macro client")
    }

    /// Publie l'état de la batterie.
    #[alljoyn_call(interface = "net.allplay.mcu_system", name = "SetBatteryState")]
    pub async fn set_battery_state(
        &self,
        on_battery: bool,
        charge_level: u8,
        battery_life: i32,
        time_to_full_charge: i32,
    ) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Indique si le MCU est inactif.
    #[alljoyn_call(interface = "net.allplay.mcu_system", name = "SetMcuIdle")]
    pub async fn set_mcu_idle(&self, is_idle: bool) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Éteint ou redémarre l'appareil.
    #[alljoyn_call(interface = "net.allplay.mcu_system", name = "Shutdown")]
    pub async fn shutdown(&self, restart: bool) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Démarre la procédure d'installation.
    #[alljoyn_call(interface = "net.allplay.mcu_system", name = "StartSetup")]
    pub async fn start_setup(&self) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Active ou désactive le Wi-Fi.
    #[alljoyn_call(interface = "net.allplay.mcu_system", name = "WiFiEnable")]
    pub async fn wifi_enable(&self, enable: bool) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `BatteryStateChanged`.
    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "BatteryStateChanged")]
    pub async fn battery_state_changed(&self, state: BatteryState) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `DisplayNameChanged`.
    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "DisplayNameChanged")]
    pub async fn display_name_changed(&self, display_name: String) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `NetworkInfoChanged`.
    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "NetworkInfoChanged")]
    pub async fn network_info_changed(&self, network_info: NetworkInfo) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `NetworkInfoChanged2`.
    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "NetworkInfoChanged2")]
    pub async fn network_info_changed2(
        &self,
        network_info2: Vec<NetworkInfoEntry>,
    ) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `PasswordChanged`.
    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "PasswordChanged")]
    pub async fn password_changed(&self) -> Result<Signal<'_, ()>, BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `RebootStarted`.
    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "RebootStarted")]
    pub async fn reboot_started(&self) -> Result<Signal<'_, ()>, BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `ScriptResult`.
    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "ScriptResult")]
    pub async fn script_result(
        &self,
        id: u32,
        exitstatus: i32,
        termsig: i32,
        stdout: String,
        stderr: String,
    ) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `SystemModeChanged`.
    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "SystemModeChanged")]
    pub async fn system_mode_changed(&self, mode: i32) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `WpsResult`.
    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "WpsResult")]
    pub async fn wps_result(&self, result: i32) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }
}

impl McuSystemClient<'_> {
    /// Crée un client pour `destination` sur l'objet système du MCU.
    pub fn for_service<'a>(
        bus: &'a BusAttachment,
        destination: impl Into<String>,
    ) -> McuSystemClient<'a> {
        McuSystemClient::new(bus).with_destination(destination)
    }

    async fn property<T: AllJoynValue>(&self, property_name: &str) -> Result<T, BusError> {
        property::get(
            self.__alljoyn_bus,
            &self.__alljoyn_destination,
            &self.__alljoyn_path,
            self.__alljoyn_session_id,
            MCU_SYSTEM_INTERFACE,
            property_name,
        )
        .await
    }

    async fn set_property<T: AllJoynValue>(
        &self,
        property_name: &str,
        value: T,
    ) -> Result<(), BusError> {
        property::set(
            self.__alljoyn_bus,
            &self.__alljoyn_destination,
            &self.__alljoyn_path,
            self.__alljoyn_session_id,
            MCU_SYSTEM_INTERFACE,
            property_name,
            value,
        )
        .await
    }

    /// Lit la propriété `BatteryState`.
    pub async fn battery_state(&self) -> Result<BatteryState, BusError> {
        self.property("BatteryState").await
    }

    /// Lit la propriété `FirmwareVersion`.
    pub async fn firmware_version(&self) -> Result<String, BusError> {
        self.property("FirmwareVersion").await
    }

    /// Lit la propriété `IsPasswordSet`.
    pub async fn is_password_set(&self) -> Result<bool, BusError> {
        self.property("IsPasswordSet").await
    }

    /// Lit la propriété `NetworkInfo`.
    pub async fn network_info(&self) -> Result<NetworkInfo, BusError> {
        self.property("NetworkInfo").await
    }

    /// Lit la propriété `NetworkInfo2`.
    pub async fn network_info2(&self) -> Result<Vec<NetworkInfoEntry>, BusError> {
        self.property("NetworkInfo2").await
    }

    /// Lit la propriété `RSSI`.
    pub async fn rssi(&self) -> Result<Vec<i32>, BusError> {
        self.property("RSSI").await
    }

    /// Lit la propriété `ResamplingMode`.
    pub async fn resampling_mode(&self) -> Result<i32, BusError> {
        self.property("ResamplingMode").await
    }

    /// Écrit la propriété `ResamplingMode`.
    pub async fn set_resampling_mode(&self, mode: i32) -> Result<(), BusError> {
        self.set_property("ResamplingMode", mode).await
    }

    /// Lit la propriété `SystemMode`.
    pub async fn system_mode(&self) -> Result<i32, BusError> {
        self.property("SystemMode").await
    }

    /// Lit la propriété `Version`.
    pub async fn version(&self) -> Result<u16, BusError> {
        self.property("Version").await
    }
}
