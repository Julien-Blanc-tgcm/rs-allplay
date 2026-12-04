// SPDX-License-Identifier: BSL-1.0
//! Objet AllJoyn `/net/allplay/Firmware`.

use alljoyn::{alljoyn_service, alljoyn_service_impl, BusAttachment, BusError};
use allplay_client_base::types::FirmwareUpdateStatus;

use crate::system::FirmwareHandler;

/// Objet `/net/allplay/Firmware` et son interface `net.allplay.Firmware`.
///
/// Utilisez [`crate::SystemService::firmware`] pour accéder aux émetteurs de
/// signaux générés par la macro.
#[alljoyn_service(name = "net.allplay.mcu_system", path = "/net/allplay/Firmware")]
pub struct FirmwareObject<'a, H> {
    handler: &'a H,
}

impl<'a, H> FirmwareObject<'a, H> {
    pub(crate) fn new(handler: &'a H) -> Self {
        Self { handler }
    }
}

#[alljoyn_service_impl]
impl<'a, H> FirmwareObject<'a, H>
where
    H: FirmwareHandler,
{
    #[alljoyn_method(
        interface = "net.allplay.Firmware",
        name = "Check",
        out_names("avail", "version", "url")
    )]
    async fn check(&self) -> Result<(bool, String, String), String> {
        FirmwareHandler::check(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.Firmware", name = "ClearUpdateStatus")]
    async fn clear_update_status(&self) -> Result<(), String> {
        FirmwareHandler::clear_update_status(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.Firmware", name = "SetMcuVersion")]
    async fn set_mcu_version(
        &self,
        #[alljoyn_arg(name = "version")] version: String,
        #[alljoyn_arg(name = "reboot")] reboot: i32,
    ) -> Result<(), String> {
        FirmwareHandler::set_mcu_version(self.handler, version, reboot)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.Firmware", name = "Update", no_reply = true)]
    async fn update(&self) -> Result<(), String> {
        FirmwareHandler::update(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(
        interface = "net.allplay.Firmware",
        name = "UpdateFromURL",
        no_reply = true
    )]
    async fn update_from_url(
        &self,
        #[alljoyn_arg(name = "url")] url: String,
    ) -> Result<(), String> {
        FirmwareHandler::update_from_url(self.handler, url)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.Firmware", name = "AutoUpdate")]
    async fn auto_update(&self) -> Result<bool, String> {
        FirmwareHandler::auto_update(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.Firmware", name = "AutoUpdate")]
    async fn set_auto_update(&self, value: bool) -> Result<(), String> {
        FirmwareHandler::set_auto_update(self.handler, value)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.Firmware", name = "CurrentVersion")]
    async fn current_version(&self) -> Result<String, String> {
        FirmwareHandler::current_version(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.Firmware", name = "UpdateStatus")]
    async fn update_status(&self) -> Result<FirmwareUpdateStatus, String> {
        FirmwareHandler::update_status(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.Firmware", name = "Version")]
    async fn version(&self) -> Result<u16, String> {
        FirmwareHandler::version(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_signal(interface = "net.allplay.Firmware", name = "AutoUpdateChanged")]
    pub async fn emit_firmware_auto_update_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "AutoUpdate")] auto_update: bool,
    ) -> Result<(), BusError> {
        let _ = (bus, auto_update);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.Firmware", name = "StartMcuUpdate")]
    pub async fn emit_firmware_start_mcu_update(
        &self,
        bus: &BusAttachment,
    ) -> Result<(), BusError> {
        let _ = bus;
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.Firmware", name = "UpdateAvailable")]
    pub async fn emit_firmware_update_available(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "version")] version: String,
        #[alljoyn_arg(name = "url")] url: String,
    ) -> Result<(), BusError> {
        let _ = (bus, version, url);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.Firmware", name = "UpdateStatus")]
    pub async fn emit_firmware_update_status(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "status")] status: i32,
    ) -> Result<(), BusError> {
        let _ = (bus, status);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.Firmware", name = "UpdateStatusChanged")]
    pub async fn emit_firmware_update_status_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "status")] status: FirmwareUpdateStatus,
    ) -> Result<(), BusError> {
        let _ = (bus, status);
        unreachable!("la macro génère le corps de l'émetteur")
    }
}
