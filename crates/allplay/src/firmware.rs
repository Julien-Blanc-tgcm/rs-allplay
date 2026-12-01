// SPDX-License-Identifier: BSL-1.0
//! Client de l'interface `net.allplay.Firmware`.

use alljoyn::{
    alljoyn_client, alljoyn_client_impl, AllJoynValue, BusAttachment, BusError, Signal, Value,
};

use crate::{constants::FIRMWARE_INTERFACE, property, transport, types::FirmwareUpdateStatus};

/// Client de `net.allplay.Firmware`.
///
/// Le nom configuré ici n'est qu'une destination par défaut. Le device réel
/// annonce son propre nom unique, à passer à [`FirmwareClient::for_service`]
/// avec l'identifiant de session correspondant.
#[alljoyn_client(name = "net.allplay.Firmware", path = "/net/allplay/Firmware")]
pub struct FirmwareClient;

#[alljoyn_client_impl]
impl FirmwareClient {
    /// Vérifie la disponibilité d'une mise à jour.
    #[alljoyn_call(interface = "net.allplay.Firmware", name = "Check")]
    pub async fn check(&self) -> Result<(bool, String, String), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Efface l'état de mise à jour.
    #[alljoyn_call(interface = "net.allplay.Firmware", name = "ClearUpdateStatus")]
    pub async fn clear_update_status(&self) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Définit la version du MCU et un éventuel redémarrage.
    #[alljoyn_call(interface = "net.allplay.Firmware", name = "SetMcuVersion")]
    pub async fn set_mcu_version(&self, version: String, reboot: i32) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `AutoUpdateChanged`.
    #[alljoyn_signal(interface = "net.allplay.Firmware", name = "AutoUpdateChanged")]
    pub async fn auto_update_changed(&self, auto_update: bool) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `StartMcuUpdate`.
    #[alljoyn_signal(interface = "net.allplay.Firmware", name = "StartMcuUpdate")]
    pub async fn start_mcu_update(&self) -> Result<Signal<'_, ()>, BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `UpdateAvailable`.
    #[alljoyn_signal(interface = "net.allplay.Firmware", name = "UpdateAvailable")]
    pub async fn update_available(&self, version: String, url: String) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `UpdateStatus`.
    #[alljoyn_signal(interface = "net.allplay.Firmware", name = "UpdateStatus")]
    pub async fn subscribe_update_status(&self, status: i32) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `UpdateStatusChanged`.
    #[alljoyn_signal(interface = "net.allplay.Firmware", name = "UpdateStatusChanged")]
    pub async fn update_status_changed(
        &self,
        status: FirmwareUpdateStatus,
    ) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }
}

impl FirmwareClient<'_> {
    /// Crée un client pour `destination` sur l'objet firmware AllPlay.
    pub fn for_service<'a>(
        bus: &'a BusAttachment,
        destination: impl Into<String>,
    ) -> FirmwareClient<'a> {
        FirmwareClient::new(bus).with_destination(destination)
    }

    /// Envoie `Update` sans attendre de réponse.
    pub async fn update(&self) -> Result<(), BusError> {
        transport::call_no_reply(
            self.__alljoyn_bus,
            &self.__alljoyn_destination,
            &self.__alljoyn_path,
            self.__alljoyn_session_id,
            FIRMWARE_INTERFACE,
            "Update",
            "",
            &[],
        )
        .await
    }

    /// Envoie `UpdateFromURL` sans attendre de réponse.
    pub async fn update_from_url(&self, url: String) -> Result<(), BusError> {
        transport::call_no_reply(
            self.__alljoyn_bus,
            &self.__alljoyn_destination,
            &self.__alljoyn_path,
            self.__alljoyn_session_id,
            FIRMWARE_INTERFACE,
            "UpdateFromURL",
            "s",
            &[Value::String(url)],
        )
        .await
    }

    async fn property<T: AllJoynValue>(&self, property_name: &str) -> Result<T, BusError> {
        property::get(
            self.__alljoyn_bus,
            &self.__alljoyn_destination,
            &self.__alljoyn_path,
            self.__alljoyn_session_id,
            FIRMWARE_INTERFACE,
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
            FIRMWARE_INTERFACE,
            property_name,
            value,
        )
        .await
    }

    /// Lit la propriété `AutoUpdate`.
    pub async fn auto_update(&self) -> Result<bool, BusError> {
        self.property("AutoUpdate").await
    }

    /// Écrit la propriété `AutoUpdate`.
    pub async fn set_auto_update(&self, enabled: bool) -> Result<(), BusError> {
        self.set_property("AutoUpdate", enabled).await
    }

    /// Lit la propriété `CurrentVersion`.
    pub async fn current_version(&self) -> Result<String, BusError> {
        self.property("CurrentVersion").await
    }

    /// Lit la propriété `UpdateStatus`.
    pub async fn update_status(&self) -> Result<FirmwareUpdateStatus, BusError> {
        self.property("UpdateStatus").await
    }

    /// Lit la propriété `Version`.
    pub async fn version(&self) -> Result<u16, BusError> {
        self.property("Version").await
    }
}
