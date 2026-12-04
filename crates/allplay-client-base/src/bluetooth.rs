// SPDX-License-Identifier: BSL-1.0
//! Client de l'interface `net.allplay.mcu_system.Bluetooth.Control`.

use alljoyn::{alljoyn_client, alljoyn_client_impl, AllJoynValue, BusAttachment, BusError};

use crate::{constants::BLUETOOTH_CONTROL_INTERFACE, property, types::BluetoothState};

/// Client de `net.allplay.mcu_system.Bluetooth.Control`.
#[alljoyn_client(name = "net.allplay.mcu_system", path = "/net/allplay/mcu_system")]
pub struct BluetoothControlClient;

#[alljoyn_client_impl]
impl BluetoothControlClient {
    /// S'abonne à `EnabledChanged`.
    #[alljoyn_signal(
        interface = "net.allplay.mcu_system.Bluetooth.Control",
        name = "EnabledChanged"
    )]
    pub async fn enabled_changed(&self, enabled: bool) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `PairableChanged`.
    #[alljoyn_signal(
        interface = "net.allplay.mcu_system.Bluetooth.Control",
        name = "PairableChanged"
    )]
    pub async fn pairable_changed(&self, pairable: bool) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `StateChanged`.
    #[alljoyn_signal(
        interface = "net.allplay.mcu_system.Bluetooth.Control",
        name = "StateChanged"
    )]
    pub async fn state_changed(&self, state: BluetoothState) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }
}

impl BluetoothControlClient<'_> {
    /// Crée un client pour `destination` sur l'objet système du MCU.
    pub fn for_service<'a>(
        bus: &'a BusAttachment,
        destination: impl Into<String>,
    ) -> BluetoothControlClient<'a> {
        BluetoothControlClient::new(bus).with_destination(destination)
    }

    async fn property<T: AllJoynValue>(&self, property_name: &str) -> Result<T, BusError> {
        property::get(
            self.__alljoyn_bus,
            &self.__alljoyn_destination,
            &self.__alljoyn_path,
            self.__alljoyn_session_id,
            BLUETOOTH_CONTROL_INTERFACE,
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
            BLUETOOTH_CONTROL_INTERFACE,
            property_name,
            value,
        )
        .await
    }

    /// Lit la propriété `Enabled`.
    pub async fn enabled(&self) -> Result<bool, BusError> {
        self.property("Enabled").await
    }

    /// Écrit la propriété `Enabled`.
    pub async fn set_enabled(&self, enabled: bool) -> Result<(), BusError> {
        self.set_property("Enabled", enabled).await
    }

    /// Lit la propriété `Pairable`.
    pub async fn pairable(&self) -> Result<bool, BusError> {
        self.property("Pairable").await
    }

    /// Écrit la propriété `Pairable`.
    pub async fn set_pairable(&self, pairable: bool) -> Result<(), BusError> {
        self.set_property("Pairable", pairable).await
    }

    /// Lit la propriété `State`.
    pub async fn state(&self) -> Result<BluetoothState, BusError> {
        self.property("State").await
    }

    /// Lit la propriété `Version`.
    pub async fn version(&self) -> Result<u16, BusError> {
        self.property("Version").await
    }
}
