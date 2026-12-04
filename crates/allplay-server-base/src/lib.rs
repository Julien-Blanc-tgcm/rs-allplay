// SPDX-License-Identifier: BSL-1.0
#![allow(async_fn_in_trait)]
//! Implémentation serveur d'AllPlay au-dessus d'AllJoyn.
//!
//! Ce crate mappe les interfaces AllPlay relevées dans `introspection/` avec
//! les macros de service d'`alljoyn` et expose des traits de handler. Un device
//! n'a pas besoin de modifier le crate : il implémente les méthodes utiles et
//! laisse les autres renvoyer l'erreur par défaut
//! [`ServiceError::not_supported`].
//!
//! Les traits de handler déclarent des méthodes `async fn`. Aucune borne
//! `Send` n'est imposée : le service est piloté par la boucle de l'application
//! hôte, sur la même tâche que la répartition AllJoyn, et les handlers peuvent
//! donc rester mono-thread. L'application reste libre d'ajouter ses propres
//! garanties `Send` si elle déplace un handler entre tâches.
//!
//! # Deux endpoints, sept interfaces
//!
//! | Service | Interface | Objet |
//! | --- | --- | --- |
//! | [`MediaPlayerService`] | `net.allplay.MediaPlayer` | `/net/allplay/MediaPlayer` |
//! | [`MediaPlayerService`] | `net.allplay.ZoneManager` | `/net/allplay/MediaPlayer` |
//! | [`MediaPlayerService`] | `net.allplay.MCU` | `/net/allplay/MediaPlayer` |
//! | [`MediaPlayerService`] | `org.alljoyn.Control.Volume` | `/net/allplay/MediaPlayer` |
//! | [`SystemService`] | `net.allplay.Firmware` | `/net/allplay/Firmware` |
//! | [`SystemService`] | `net.allplay.mcu_system` | `/net/allplay/mcu_system` |
//! | [`SystemService`] | `net.allplay.mcu_system.Bluetooth.Control` | `/net/allplay/mcu_system` |
//!
//! L'endpoint média utilise le port de session `1`, l'endpoint système le port
//! `1000`. Les interfaces d'un même objet sont regroupées dans une seule
//! structure annotée par la macro de service : [`MediaPlayerObject`] pour
//! l'objet média, [`FirmwareObject`] et [`McuSystemObject`] pour les deux objets
//! du endpoint système.
//!
//! # Implémenter un device
//!
//! Les traits sont regroupés par interface. Chaque méthode a une
//! implémentation par défaut qui renvoie une erreur `NotSupported` vers le
//! client AllJoyn. Il suffit de redéfinir les méthodes prises en charge :
//!
//! ```no_run
//! use allplay_server_base::{
//!     alljoyn::BusAttachment, BluetoothControlHandler, FirmwareHandler,
//!     HandlerResult, McuHandler, McuSystemHandler, MediaPlayerHandler,
//!     MediaPlayerService, ServiceError, SystemService, VolumeHandler,
//!     ZoneManagerHandler,
//! };
//!
//! struct Device;
//!
//! impl MediaPlayerHandler for Device {
//!     async fn play(
//!         &self,
//!         _item_index: i32,
//!         _start_position_msecs: i64,
//!         _pause_state_only: bool,
//!     ) -> HandlerResult<()> {
//!         // Démarrer la lecture...
//!         Ok(())
//!     }
//!
//!     async fn version(&self) -> HandlerResult<u16> {
//!         Ok(1)
//!     }
//! }
//!
//! // Les interfaces non prises en charge gardent les implémentations par
//! // défaut ; ces blocs vides suffisent à composer le service.
//! impl ZoneManagerHandler for Device {}
//! impl McuHandler for Device {}
//! impl VolumeHandler for Device {}
//! impl FirmwareHandler for Device {}
//! impl McuSystemHandler for Device {}
//! impl BluetoothControlHandler for Device {}
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let bus = BusAttachment::new();
//! bus.connect_tcp("127.0.0.1:9955").await?;
//!
//! let media = MediaPlayerService::new(Device);
//! let system = SystemService::new(Device);
//!
//! let media_registration = media.register_alljoyn_as(&bus, ":example.device.1").await?;
//! let system_registration = system.register_alljoyn_as(&bus, ":example.device.2").await?;
//! # let _ = (media_registration, system_registration);
//! # Ok(())
//! # }
//! ```
//!
//! # Boucle de service
//!
//! Le service ne prend pas possession de la boucle Tokio : l'application
//! choisit quoi faire des messages et des demandes de session. Le schéma est
//! le même que pour un service AllJoyn classique :
//!
//! ```no_run
//! # use allplay_server_base::{
//! #     alljoyn::{BusAttachment, MessageType, SessionPortEvent},
//! #     MediaPlayerService, ServiceError,
//! # };
//! # struct Device;
//! # impl allplay_server_base::MediaPlayerHandler for Device {}
//! # impl allplay_server_base::ZoneManagerHandler for Device {}
//! # impl allplay_server_base::McuHandler for Device {}
//! # impl allplay_server_base::VolumeHandler for Device {}
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let bus = BusAttachment::new();
//! bus.connect_tcp("127.0.0.1:9955").await?;
//! let service = MediaPlayerService::new(Device);
//! let mut registration = service.register_alljoyn_as(&bus, ":example.device").await?;
//!
//! loop {
//!     tokio::select! {
//!         message = bus.receive() => {
//!             let message = message?;
//!             if message.message_type == MessageType::MethodCall
//!                 && !service.dispatch_alljoyn(&bus, &message).await?
//!             {
//!                 bus.reply_with_error(
//!                     &message,
//!                     allplay_server_base::alljoyn::names::DBUS_ERROR_UNKNOWN_OBJECT,
//!                     "objet non exporté",
//!                 ).await?;
//!             }
//!         }
//!         event = registration.sessions.recv() => {
//!             if let SessionPortEvent::JoinRequested(request) = event? {
//!                 registration.sessions.respond_to_join(&request, true).await?;
//!             }
//!         }
//!     }
//! }
//! # #[allow(unreachable_code)]
//! # Ok(())
//! # }
//! ```
//!
//! # Signaux
//!
//! Les émetteurs de signaux et de `PropertiesChanged` sont générés par la
//! macro. Ils restent explicites : un `Set` réussi n'émet rien automatiquement.
//! Les émetteurs de propriété sont préfixés par le nom de l'interface afin de
//! distinguer les propriétés homonymes ; les signaux sans argument prennent
//! seulement le bus :
//!
//! ```no_run
//! # use allplay_server_base::{
//! #     alljoyn::BusAttachment, McuHandler, MediaPlayerHandler, MediaPlayerService,
//! #     VolumeHandler, ZoneManagerHandler,
//! # };
//! # struct Device;
//! # impl MediaPlayerHandler for Device {}
//! # impl ZoneManagerHandler for Device {}
//! # impl McuHandler for Device {}
//! # impl VolumeHandler for Device {}
//! # async fn example(bus: &BusAttachment) -> Result<(), Box<dyn std::error::Error>> {
//! let service = MediaPlayerService::new(Device);
//!
//! // Signal net.allplay.MediaPlayer.EndOfPlayback (sans argument).
//! service
//!     .media_player()
//!     .emit_media_player_end_of_playback(bus)
//!     .await?;
//!
//! // Signal net.allplay.MediaPlayer.PlayStateChanged.
//! // service.media_player().emit_media_player_play_state_changed(bus, state).await?;
//!
//! // Notifications standard des propriétés générées par la macro.
//! service
//!     .media_player()
//!     .org_alljoyn_control_volume_volume_changed(bus, 42)
//!     .await?;
//! # Ok(())
//! # }
//! ```
//!
//! # Propriétés et état partagé
//!
//! Les méthodes de handler reçoivent `&self`. Pour modifier un état partagé,
//! utilisez une synchronisation intérieure (`Atomic*`, `Mutex`, etc.). Les
//! quatre traits du endpoint média peuvent être implémentés par la même
//! structure, ce qui permet de partager naturellement l'état entre
//! `net.allplay.MediaPlayer`, `net.allplay.MCU` et `org.alljoyn.Control.Volume`.
//!
//! # Enregistrement et nom de service
//!
//! L'enregistrement annonce les objets dans `About`, lie le port de session
//! attendu (`1` ou `1000`) et prend le nom demandé. Un device réel possède un
//! nom unique attribué par le routeur, par exemple `:example.device.1` : les
//! méthodes `register_alljoyn_as` acceptent ce nom. Les méthodes
//! `register_alljoyn` sans suffixe utilisent un nom de service par défaut et
//! sont principalement destinées aux essais.
//!
//! Les descriptions d'objets proviennent des macros
//! (`alljoyn_object_descriptions`) et sont regroupées dans un seul
//! `About.Announce` via `BusAttachment::register_service_objects`, avec le port
//! `1` ou `1000` attendu par AllPlay.
//!
//! Les méthodes sans réponse `Firmware.Update` et `Firmware.UpdateFromURL`
//! sont déclarées avec `no_reply = true` : l'introspection porte bien
//! l'annotation `org.freedesktop.DBus.Method.NoReply`.
//!
//! # Limites actuelles
//!
//! * Les interfaces AllJoyn standard (`org.alljoyn.About`,
//!   `org.alljoyn.Config`, `org.alljoyn.Onboarding`, `org.alljoyn.Icon`) et
//!   `org.allseen.Introspectable` ne sont pas encore exposées. Seule
//!   l'annonce `About` est émise à l'enregistrement.
//! * Le dispatch généré par `alljoyn` renvoie encore une réponse vide aux
//!   méthodes marquées `NoReply` ; les clients doivent se fier à l'annotation
//!   d'introspection.
//! * Le routage AllJoyn et les sessions restent à la charge de l'application
//!   hôte, qui utilise `BusAttachment` et la boucle illustrée ci-dessus.

pub use alljoyn;
pub use allplay_client_base;

pub mod error;
pub mod media_player;
pub mod system;

pub use alljoyn::ServiceRegistration;

pub use error::{HandlerResult, ServiceError};
pub use media_player::{
    McuHandler, MediaPlayerHandler, MediaPlayerObject, MediaPlayerService, VolumeHandler,
    ZoneManagerHandler,
};
pub use system::{
    BluetoothControlHandler, FirmwareHandler, FirmwareObject, McuSystemHandler, McuSystemObject,
    SystemService,
};
