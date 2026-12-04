// SPDX-License-Identifier: BSL-1.0
//! Objet AllJoyn `/net/allplay/mcu_system`.
//!
//! L'objet expose `net.allplay.mcu_system` et
//! `net.allplay.mcu_system.Bluetooth.Control`. Les deux interfaces sont
//! regroupées dans une seule structure annotée par la macro de service.

use alljoyn::{alljoyn_service, alljoyn_service_impl, BusAttachment, BusError};
use allplay_client_base::types::{BatteryState, BluetoothState, NetworkInfo, NetworkInfoEntry};

use crate::system::{BluetoothControlHandler, McuSystemHandler};

/// Objet `/net/allplay/mcu_system` et ses deux interfaces.
///
/// Utilisez [`crate::SystemService::mcu_system`] pour accéder aux émetteurs de
/// signaux générés par la macro.
#[alljoyn_service(name = "net.allplay.mcu_system", path = "/net/allplay/mcu_system")]
pub struct McuSystemObject<'a, H> {
    handler: &'a H,
}

impl<'a, H> McuSystemObject<'a, H> {
    pub(crate) fn new(handler: &'a H) -> Self {
        Self { handler }
    }
}

#[alljoyn_service_impl]
impl<'a, H> McuSystemObject<'a, H>
where
    H: McuSystemHandler + BluetoothControlHandler,
{
    // ------------------------------------------------------------------
    // net.allplay.mcu_system
    // ------------------------------------------------------------------

    #[alljoyn_method(interface = "net.allplay.mcu_system", name = "ConnectWiFi")]
    async fn connect_wifi(
        &self,
        #[alljoyn_arg(name = "ssid")] ssid: String,
        #[alljoyn_arg(name = "password")] password: String,
    ) -> Result<(), String> {
        McuSystemHandler::connect_wifi(self.handler, ssid, password)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.mcu_system", name = "DirectModeEnable")]
    async fn direct_mode_enable(
        &self,
        #[alljoyn_arg(name = "enable")] enable: bool,
    ) -> Result<(), String> {
        McuSystemHandler::direct_mode_enable(self.handler, enable)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.mcu_system", name = "RequestWps")]
    async fn request_wps(
        &self,
        #[alljoyn_arg(name = "wpsType")] wps_type: i32,
        #[alljoyn_arg(name = "pin")] pin: i32,
    ) -> Result<(), String> {
        McuSystemHandler::request_wps(self.handler, wps_type, pin)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.mcu_system", name = "ResetToFactory")]
    async fn reset_to_factory(
        &self,
        #[alljoyn_arg(name = "action")] action: u32,
    ) -> Result<(), String> {
        McuSystemHandler::reset_to_factory(self.handler, action)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(
        interface = "net.allplay.mcu_system",
        name = "RunScript",
        out_names("id")
    )]
    async fn run_script(
        &self,
        #[alljoyn_arg(name = "script")] script: String,
        #[alljoyn_arg(name = "stdoutMaxLen")] stdout_max_len: u32,
        #[alljoyn_arg(name = "stderrMaxLen")] stderr_max_len: u32,
    ) -> Result<u32, String> {
        McuSystemHandler::run_script(self.handler, script, stdout_max_len, stderr_max_len)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.mcu_system", name = "SetBatteryState")]
    async fn set_battery_state(
        &self,
        #[alljoyn_arg(name = "onBattery")] on_battery: bool,
        #[alljoyn_arg(name = "chargeLevel")] charge_level: u8,
        #[alljoyn_arg(name = "batteryLife")] battery_life: i32,
        #[alljoyn_arg(name = "timeToFullCharge")] time_to_full_charge: i32,
    ) -> Result<(), String> {
        McuSystemHandler::set_battery_state(
            self.handler,
            on_battery,
            charge_level,
            battery_life,
            time_to_full_charge,
        )
        .await
        .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.mcu_system", name = "SetMcuIdle")]
    async fn set_mcu_idle(
        &self,
        #[alljoyn_arg(name = "isIdle")] is_idle: bool,
    ) -> Result<(), String> {
        McuSystemHandler::set_mcu_idle(self.handler, is_idle)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.mcu_system", name = "Shutdown")]
    async fn shutdown(&self, #[alljoyn_arg(name = "restart")] restart: bool) -> Result<(), String> {
        McuSystemHandler::shutdown(self.handler, restart)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.mcu_system", name = "StartSetup")]
    async fn start_setup(&self) -> Result<(), String> {
        McuSystemHandler::start_setup(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.mcu_system", name = "WiFiEnable")]
    async fn wifi_enable(
        &self,
        #[alljoyn_arg(name = "enable")] enable: bool,
    ) -> Result<(), String> {
        McuSystemHandler::wifi_enable(self.handler, enable)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.mcu_system", name = "BatteryState")]
    async fn battery_state(&self) -> Result<BatteryState, String> {
        McuSystemHandler::battery_state(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.mcu_system", name = "FirmwareVersion")]
    async fn firmware_version(&self) -> Result<String, String> {
        McuSystemHandler::firmware_version(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.mcu_system", name = "IsPasswordSet")]
    async fn is_password_set(&self) -> Result<bool, String> {
        McuSystemHandler::is_password_set(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.mcu_system", name = "NetworkInfo")]
    async fn network_info(&self) -> Result<NetworkInfo, String> {
        McuSystemHandler::network_info(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.mcu_system", name = "NetworkInfo2")]
    async fn network_info2(&self) -> Result<Vec<NetworkInfoEntry>, String> {
        McuSystemHandler::network_info2(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.mcu_system", name = "RSSI")]
    async fn rssi(&self) -> Result<Vec<i32>, String> {
        McuSystemHandler::rssi(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.mcu_system", name = "ResamplingMode")]
    async fn resampling_mode(&self) -> Result<i32, String> {
        McuSystemHandler::resampling_mode(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.mcu_system", name = "ResamplingMode")]
    async fn set_resampling_mode(&self, value: i32) -> Result<(), String> {
        McuSystemHandler::set_resampling_mode(self.handler, value)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.mcu_system", name = "SystemMode")]
    async fn system_mode(&self) -> Result<i32, String> {
        McuSystemHandler::system_mode(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.mcu_system", name = "Version")]
    async fn mcu_system_version(&self) -> Result<u16, String> {
        McuSystemHandler::version(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "BatteryStateChanged")]
    pub async fn emit_mcu_system_battery_state_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "state")] state: BatteryState,
    ) -> Result<(), BusError> {
        let _ = (bus, state);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "DisplayNameChanged")]
    pub async fn emit_mcu_system_display_name_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "displayName")] display_name: String,
    ) -> Result<(), BusError> {
        let _ = (bus, display_name);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "NetworkInfoChanged")]
    pub async fn emit_mcu_system_network_info_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "networkInfo")] network_info: NetworkInfo,
    ) -> Result<(), BusError> {
        let _ = (bus, network_info);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "NetworkInfoChanged2")]
    pub async fn emit_mcu_system_network_info_changed2(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "networkInfo2")] network_info2: Vec<NetworkInfoEntry>,
    ) -> Result<(), BusError> {
        let _ = (bus, network_info2);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "PasswordChanged")]
    pub async fn emit_mcu_system_password_changed(
        &self,
        bus: &BusAttachment,
    ) -> Result<(), BusError> {
        let _ = bus;
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "RebootStarted")]
    pub async fn emit_mcu_system_reboot_started(
        &self,
        bus: &BusAttachment,
    ) -> Result<(), BusError> {
        let _ = bus;
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "ScriptResult")]
    pub async fn emit_mcu_system_script_result(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "id")] id: u32,
        #[alljoyn_arg(name = "exitstatus")] exitstatus: i32,
        #[alljoyn_arg(name = "termsig")] termsig: i32,
        #[alljoyn_arg(name = "stdout")] stdout: String,
        #[alljoyn_arg(name = "stderr")] stderr: String,
    ) -> Result<(), BusError> {
        let _ = (bus, id, exitstatus, termsig, stdout, stderr);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "SystemModeChanged")]
    pub async fn emit_mcu_system_system_mode_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "mode")] mode: i32,
    ) -> Result<(), BusError> {
        let _ = (bus, mode);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.mcu_system", name = "WpsResult")]
    pub async fn emit_mcu_system_wps_result(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "result")] result: i32,
    ) -> Result<(), BusError> {
        let _ = (bus, result);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    // ------------------------------------------------------------------
    // net.allplay.mcu_system.Bluetooth.Control
    // ------------------------------------------------------------------

    #[alljoyn_property(
        interface = "net.allplay.mcu_system.Bluetooth.Control",
        name = "Enabled"
    )]
    async fn bluetooth_enabled(&self) -> Result<bool, String> {
        BluetoothControlHandler::enabled(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(
        interface = "net.allplay.mcu_system.Bluetooth.Control",
        name = "Enabled"
    )]
    async fn set_bluetooth_enabled(&self, value: bool) -> Result<(), String> {
        BluetoothControlHandler::set_enabled(self.handler, value)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(
        interface = "net.allplay.mcu_system.Bluetooth.Control",
        name = "Pairable"
    )]
    async fn pairable(&self) -> Result<bool, String> {
        BluetoothControlHandler::pairable(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(
        interface = "net.allplay.mcu_system.Bluetooth.Control",
        name = "Pairable"
    )]
    async fn set_pairable(&self, value: bool) -> Result<(), String> {
        BluetoothControlHandler::set_pairable(self.handler, value)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.mcu_system.Bluetooth.Control", name = "State")]
    async fn bluetooth_state(&self) -> Result<BluetoothState, String> {
        BluetoothControlHandler::state(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(
        interface = "net.allplay.mcu_system.Bluetooth.Control",
        name = "Version"
    )]
    async fn bluetooth_version(&self) -> Result<u16, String> {
        BluetoothControlHandler::version(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_signal(
        interface = "net.allplay.mcu_system.Bluetooth.Control",
        name = "EnabledChanged"
    )]
    pub async fn emit_bluetooth_enabled_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "enabled")] enabled: bool,
    ) -> Result<(), BusError> {
        let _ = (bus, enabled);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(
        interface = "net.allplay.mcu_system.Bluetooth.Control",
        name = "PairableChanged"
    )]
    pub async fn emit_bluetooth_pairable_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "pairable")] pairable: bool,
    ) -> Result<(), BusError> {
        let _ = (bus, pairable);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(
        interface = "net.allplay.mcu_system.Bluetooth.Control",
        name = "StateChanged"
    )]
    pub async fn emit_bluetooth_state_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "state")] state: BluetoothState,
    ) -> Result<(), BusError> {
        let _ = (bus, state);
        unreachable!("la macro génère le corps de l'émetteur")
    }
}
