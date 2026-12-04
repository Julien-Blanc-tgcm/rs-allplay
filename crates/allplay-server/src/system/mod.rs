// SPDX-License-Identifier: BSL-1.0
//! Endpoint système AllPlay (port de session `1000`).
//!
//! L'endpoint expose deux objets distincts :
//!
//! * `/net/allplay/Firmware` avec `net.allplay.Firmware` ;
//! * `/net/allplay/mcu_system` avec `net.allplay.mcu_system` et
//!   `net.allplay.mcu_system.Bluetooth.Control`.
//!
//! Chaque objet est porté par sa propre structure annotée par la macro de
//! service. [`SystemService`] possède le handler applicatif, rassemble les
//! descriptions d'objets des deux structures pour une inscription et une
//! annonce uniques, puis délègue chaque message à l'objet compétent.

use alljoyn::{BusAttachment, BusError, ServiceRegistration};
use allplay_client_base::constants::{
    BLUETOOTH_CONTROL_INTERFACE, FIRMWARE_INTERFACE, FIRMWARE_PATH, MCU_SYSTEM_INTERFACE,
    MCU_SYSTEM_PATH, MCU_SYSTEM_PORT,
};

mod firmware;
mod handlers;
mod mcu_system;

pub use firmware::FirmwareObject;
pub use handlers::{BluetoothControlHandler, FirmwareHandler, McuSystemHandler};
pub use mcu_system::McuSystemObject;

/// Nom de service par défaut du endpoint système.
///
/// Il ne s'agit que d'une valeur de dépannage : en pratique un device AllPlay
/// est découvert sous son nom unique et doit être enregistré avec
/// [`SystemService::register_alljoyn_as`].
pub const DEFAULT_SERVICE_NAME: &str = "net.allplay.mcu_system";

/// Interfaces exposées sur `/net/allplay/Firmware`.
pub const FIRMWARE_INTERFACES: &[&str] = &[FIRMWARE_INTERFACE];

/// Interfaces exposées sur `/net/allplay/mcu_system`.
pub const MCU_SYSTEM_INTERFACES: &[&str] = &[MCU_SYSTEM_INTERFACE, BLUETOOTH_CONTROL_INTERFACE];

/// Serveur de l'endpoint système AllPlay.
///
/// `H` porte la logique des trois interfaces. Les méthodes non redéfinies
/// renvoient [`crate::ServiceError::not_supported`].
pub struct SystemService<H> {
    handler: H,
}

impl<H> SystemService<H> {
    /// Construit le service autour d'un handler.
    pub fn new(handler: H) -> Self {
        Self { handler }
    }

    /// Accès en lecture au handler.
    pub fn handler(&self) -> &H {
        &self.handler
    }
}

impl<H> SystemService<H>
where
    H: FirmwareHandler + McuSystemHandler + BluetoothControlHandler,
{
    /// Chemin de l'objet firmware.
    pub const FIRMWARE_OBJECT_PATH: &'static str = FIRMWARE_PATH;
    /// Chemin de l'objet système du MCU.
    pub const MCU_SYSTEM_OBJECT_PATH: &'static str = MCU_SYSTEM_PATH;
    /// Port de session attendu par les clients AllPlay.
    pub const SESSION_PORT: u16 = MCU_SYSTEM_PORT;

    /// Objet AllJoyn `/net/allplay/Firmware`.
    ///
    /// Donne accès aux émetteurs de signaux générés par la macro.
    pub fn firmware(&self) -> FirmwareObject<'_, H> {
        FirmwareObject::new(&self.handler)
    }

    /// Objet AllJoyn `/net/allplay/mcu_system`.
    ///
    /// Donne accès aux émetteurs de signaux des interfaces `mcu_system` et
    /// Bluetooth.
    pub fn mcu_system(&self) -> McuSystemObject<'_, H> {
        McuSystemObject::new(&self.handler)
    }

    /// Interfaces exposées sur `path`, si l'objet existe.
    pub fn interfaces_for(path: &str) -> Option<&'static [&'static str]> {
        match path {
            FIRMWARE_PATH => Some(FIRMWARE_INTERFACES),
            MCU_SYSTEM_PATH => Some(MCU_SYSTEM_INTERFACES),
            _ => None,
        }
    }

    /// Objets et interfaces annoncés dans `About`, générés par les macros.
    ///
    /// Les deux structures contribuent leurs descriptions ; l'inscription les
    /// regroupe dans une seule annonce `About.Announce`.
    pub fn alljoyn_object_descriptions() -> Vec<(&'static str, &'static [&'static str])> {
        let mut objects = FirmwareObject::<H>::alljoyn_object_descriptions();
        objects.extend(McuSystemObject::<H>::alljoyn_object_descriptions());
        objects
    }

    /// XML d'introspection de `/net/allplay/Firmware`.
    pub fn firmware_introspection_xml(&self) -> String {
        FirmwareObject::<H>::alljoyn_introspection_xml()
    }

    /// XML d'introspection de `/net/allplay/mcu_system`.
    pub fn mcu_system_introspection_xml(&self) -> String {
        McuSystemObject::<H>::alljoyn_introspection_xml()
    }

    /// XML d'introspection pour `path`, si l'objet existe.
    pub fn introspection_xml(&self, path: &str) -> Option<String> {
        FirmwareObject::<H>::alljoyn_introspection_xml_for(path)
            .or_else(|| McuSystemObject::<H>::alljoyn_introspection_xml_for(path))
    }

    /// Enregistre l'endpoint avec le nom de service par défaut.
    pub async fn register_alljoyn<'a>(
        &self,
        bus: &'a BusAttachment,
    ) -> Result<ServiceRegistration<'a>, BusError> {
        self.register_alljoyn_as(bus, DEFAULT_SERVICE_NAME).await
    }

    /// Enregistre les deux objets sous `name`, sur le port de session `1000`.
    ///
    /// Les deux chemins sont annoncés ensemble dans un seul `About.Announce`.
    pub async fn register_alljoyn_as<'a>(
        &self,
        bus: &'a BusAttachment,
        name: &str,
    ) -> Result<ServiceRegistration<'a>, BusError> {
        let objects = Self::alljoyn_object_descriptions();
        bus.register_service_objects(name, &objects, Some(Self::SESSION_PORT))
            .await
    }

    /// Répartit un message reçu vers l'objet compétent.
    ///
    /// Retourne `false` si le message ne concerne ni `/net/allplay/Firmware`
    /// ni `/net/allplay/mcu_system`.
    pub async fn dispatch_alljoyn(
        &self,
        bus: &BusAttachment,
        message: &alljoyn::Message,
    ) -> Result<bool, BusError> {
        if self.firmware().dispatch_alljoyn(bus, message).await? {
            return Ok(true);
        }
        self.mcu_system().dispatch_alljoyn(bus, message).await
    }
}
