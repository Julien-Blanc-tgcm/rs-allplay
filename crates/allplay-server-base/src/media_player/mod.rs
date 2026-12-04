// SPDX-License-Identifier: BSL-1.0
//! Endpoint média AllPlay (port de session `1`).
//!
//! Le device expose quatre interfaces sur le même objet
//! `/net/allplay/MediaPlayer` : `net.allplay.MediaPlayer`,
//! `net.allplay.ZoneManager`, `net.allplay.MCU` et
//! `org.alljoyn.Control.Volume`.
//!
//! Les quatre interfaces sont regroupées dans [`MediaPlayerObject`], une seule
//! structure annotée par la macro de service. [`MediaPlayerService`] possède le
//! handler applicatif et pilote l'enregistrement, l'introspection et la
//! répartition des messages.

use alljoyn::{BusAttachment, BusError, ServiceRegistration};
use allplay_client_base::constants::{
    MCU_INTERFACE, MEDIA_PLAYER_INTERFACE, MEDIA_PLAYER_PATH, MEDIA_PLAYER_PORT,
    MEDIA_PLAYER_SERVICE, VOLUME_INTERFACE, ZONE_MANAGER_INTERFACE,
};

mod handlers;
mod object;

pub use handlers::{McuHandler, MediaPlayerHandler, VolumeHandler, ZoneManagerHandler};
pub use object::MediaPlayerObject;

/// Interfaces exposées sur `/net/allplay/MediaPlayer`.
pub const INTERFACES: &[&str] = &[
    MEDIA_PLAYER_INTERFACE,
    ZONE_MANAGER_INTERFACE,
    MCU_INTERFACE,
    VOLUME_INTERFACE,
];

/// Serveur de l'endpoint média AllPlay.
///
/// `H` porte l'état et la logique du device. Il implémente les quatre traits de
/// handler ; seules les méthodes réellement prises en charge doivent être
/// redéfinies, les autres renvoient par défaut
/// [`crate::ServiceError::not_supported`].
///
/// # Exemple
///
/// ```no_run
/// use allplay_server_base::{
///     McuHandler, MediaPlayerHandler, MediaPlayerService, ServiceError, VolumeHandler,
///     ZoneManagerHandler,
/// };
///
/// #[derive(Default)]
/// struct Player;
///
/// impl MediaPlayerHandler for Player {
///     async fn play(
///         &self,
///         _item_index: i32,
///         _start_position_msecs: i64,
///         _pause_state_only: bool,
///     ) -> Result<(), ServiceError> {
///         Ok(())
///     }
/// }
///
/// // Les interfaces non prises en charge gardent les implémentations par
/// // défaut ; ces blocs vides suffisent à composer l'endpoint complet.
/// impl ZoneManagerHandler for Player {}
/// impl McuHandler for Player {}
/// impl VolumeHandler for Player {}
///
/// # async fn example(bus: &allplay_server_base::alljoyn::BusAttachment) -> Result<(), Box<dyn std::error::Error>> {
/// let service = MediaPlayerService::new(Player::default());
/// let registration = service.register_alljoyn_as(bus, ":example.device").await?;
/// // Boucle applicative : service.dispatch_alljoyn(&bus, &message).await?
/// # let _ = registration;
/// # Ok(())
/// # }
/// ```
pub struct MediaPlayerService<H> {
    handler: H,
}

impl<H> MediaPlayerService<H> {
    /// Construit le service autour d'un handler.
    pub fn new(handler: H) -> Self {
        Self { handler }
    }

    /// Accès en lecture au handler.
    pub fn handler(&self) -> &H {
        &self.handler
    }
}

impl<H> MediaPlayerService<H>
where
    H: MediaPlayerHandler + ZoneManagerHandler + McuHandler + VolumeHandler,
{
    /// Chemin de l'objet média.
    pub const OBJECT_PATH: &'static str = MEDIA_PLAYER_PATH;
    /// Port de session attendu par les clients AllPlay.
    pub const SESSION_PORT: u16 = MEDIA_PLAYER_PORT;

    /// Interfaces exposées par l'endpoint.
    pub fn interfaces() -> &'static [&'static str] {
        INTERFACES
    }

    /// Objet AllJoyn de l'endpoint.
    ///
    /// Il donne accès aux émetteurs de signaux et de `PropertiesChanged`
    /// générés par la macro, par exemple :
    /// `service.media_player().net_allplay_media_player_play_state_changed(...)`.
    pub fn media_player(&self) -> MediaPlayerObject<'_, H> {
        MediaPlayerObject::new(&self.handler)
    }

    /// Objets et interfaces annoncés dans `About`, générés par la macro.
    pub fn alljoyn_object_descriptions() -> Vec<(&'static str, &'static [&'static str])> {
        MediaPlayerObject::<H>::alljoyn_object_descriptions()
    }

    /// XML d'introspection de l'objet média.
    pub fn alljoyn_introspection_xml(&self) -> String {
        MediaPlayerObject::<H>::alljoyn_introspection_xml()
    }

    /// Enregistre l'endpoint avec le nom de service par défaut.
    ///
    /// Le nom `net.allplay.MediaPlayer` n'est qu'une valeur par défaut : un
    /// device réel possède généralement un nom unique attribué par le routeur.
    /// Utilisez [`Self::register_alljoyn_as`] avec le nom découvert.
    pub async fn register_alljoyn<'a>(
        &self,
        bus: &'a BusAttachment,
    ) -> Result<ServiceRegistration<'a>, BusError> {
        self.register_alljoyn_as(bus, MEDIA_PLAYER_SERVICE).await
    }

    /// Enregistre l'endpoint sous `name`, sur le port de session `1`.
    pub async fn register_alljoyn_as<'a>(
        &self,
        bus: &'a BusAttachment,
        name: &str,
    ) -> Result<ServiceRegistration<'a>, BusError> {
        let objects = Self::alljoyn_object_descriptions();
        bus.register_service_objects(name, &objects, Some(Self::SESSION_PORT))
            .await
    }

    /// Répartit un message reçu.
    ///
    /// Retourne `false` si le message ne concerne pas cet objet, pour que
    /// l'application puisse le transmettre à un autre service. Retourne `true`
    /// si le message a été traité ou si une erreur AllJoyn a été renvoyée.
    pub async fn dispatch_alljoyn(
        &self,
        bus: &BusAttachment,
        message: &alljoyn::Message,
    ) -> Result<bool, BusError> {
        self.media_player().dispatch_alljoyn(bus, message).await
    }
}
