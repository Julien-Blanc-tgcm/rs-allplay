// SPDX-License-Identifier: BSL-1.0
//! Implémentation d'AllPlay au-dessus d'[`alljoyn`].
//!
//! AllPlay est un protocole audio multi-zones (multi-room) développé par
//! Qualcomm. Il n'est pas décrit publiquement et le framework AllPlay de
//! Qualcomm n'est pas distribué en code source. Comme AllPlay repose sur
//! AllJoyn pour la découverte, les sessions et les appels de méthodes, son
//! fonctionnement peut être reconstitué à partir du trafic et d'implémentations
//! tierces, par exemple
//! [`AllPlayMediaPlayer`](https://github.com/dotMorten/AllPlayMediaPlayer).
//!
//! Ce crate fournit les briques propres à AllPlay et s'appuie sur `alljoyn`
//! pour le transport et les primitives de bus.
//!
//! # Exemple
//!
//! ```
//! use allplay_client_base::alljoyn::BusAttachment;
//!
//! let bus = BusAttachment::new();
//! assert_eq!(bus.unique_name(), None);
//! ```
//!
//! Le crate réexporte [`alljoyn`] pour que les utilisateurs d'AllPlay n'aient
//! pas à déclarer eux-mêmes les deux dépendances.
//!
//! # Clients
//!
//! Les clients typés reprennent les interfaces des XML de `introspection/` :
//!
//! * [`MediaPlayerClient`] pour `net.allplay.MediaPlayer` ;
//! * [`ZoneManagerClient`] pour `net.allplay.ZoneManager` ;
//! * [`McuClient`] pour `net.allplay.MCU` ;
//! * [`VolumeClient`] pour `org.alljoyn.Control.Volume` ;
//! * [`FirmwareClient`] pour `net.allplay.Firmware` ;
//! * [`McuSystemClient`] pour `net.allplay.mcu_system` ;
//! * [`BluetoothControlClient`] pour
//!   `net.allplay.mcu_system.Bluetooth.Control`.
//!
//! Les quatre premiers vivent sur `/net/allplay/MediaPlayer` (port de session
//! `1`), les trois suivants sur un second endpoint (port de session `1000`),
//! avec des noms uniques distincts. Les constructeurs `for_service` prennent le
//! nom unique du device et le constructeur `new` utilise le nom par défaut.

pub use alljoyn;

pub mod bluetooth;
pub mod constants;
pub mod firmware;
pub mod mcu_system;
pub mod media_player;
pub mod types;

mod property;
mod transport;

pub use bluetooth::BluetoothControlClient;
pub use firmware::FirmwareClient;
pub use mcu_system::McuSystemClient;
pub use media_player::{McuClient, MediaPlayerClient, VolumeClient, ZoneManagerClient};
pub use types::{
    BatteryState, BluetoothState, FirmwareUpdateStatus, MediaItem, NetworkInfo, NetworkInfoEntry,
    PlayState, VolumeRange, ZoneInfo,
};
