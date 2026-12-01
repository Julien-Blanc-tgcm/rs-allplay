// SPDX-License-Identifier: BSL-1.0
//! Clients des interfaces exposées sur `/net/allplay/MediaPlayer`.

use std::collections::HashMap;

use alljoyn::{alljoyn_client, alljoyn_client_impl, AllJoynValue, BusAttachment, BusError, Signal};

use crate::{
    constants::{MCU_INTERFACE, MEDIA_PLAYER_INTERFACE, VOLUME_INTERFACE, ZONE_MANAGER_INTERFACE},
    property,
    types::{MediaItem, PlayState, VolumeRange, ZoneInfo},
};

/// Client de `net.allplay.MediaPlayer`.
#[alljoyn_client(name = "net.allplay.MediaPlayer", path = "/net/allplay/MediaPlayer")]
pub struct MediaPlayerClient;

#[alljoyn_client_impl]
impl MediaPlayerClient {
    /// Appelle `ForcedPrevious`.
    #[alljoyn_call(interface = "net.allplay.MediaPlayer", name = "ForcedPrevious")]
    pub async fn forced_previous(&self) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Récupère les informations du lecteur.
    #[alljoyn_call(interface = "net.allplay.MediaPlayer", name = "GetPlayerInfo")]
    pub async fn get_player_info(&self) -> Result<(String, Vec<String>, i32, ZoneInfo), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Récupère la playlist courante.
    #[alljoyn_call(interface = "net.allplay.MediaPlayer", name = "GetPlaylist")]
    pub async fn get_playlist(&self) -> Result<(Vec<MediaItem>, String, String), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Récupère le type de contrôleur et les données utilisateur de la playlist.
    #[alljoyn_call(interface = "net.allplay.MediaPlayer", name = "GetPlaylistInfo")]
    pub async fn get_playlist_info(&self) -> Result<(String, String), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Passe à l'élément suivant.
    #[alljoyn_call(interface = "net.allplay.MediaPlayer", name = "Next")]
    pub async fn next(&self) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Met la lecture en pause.
    #[alljoyn_call(interface = "net.allplay.MediaPlayer", name = "Pause")]
    pub async fn pause(&self) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Démarre la lecture à `item_index`.
    #[alljoyn_call(interface = "net.allplay.MediaPlayer", name = "Play")]
    pub async fn play(
        &self,
        item_index: i32,
        start_position_msecs: i64,
        pause_state_only: bool,
    ) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Revient à l'élément précédent.
    #[alljoyn_call(interface = "net.allplay.MediaPlayer", name = "Previous")]
    pub async fn previous(&self) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Reprend la lecture.
    #[alljoyn_call(interface = "net.allplay.MediaPlayer", name = "Resume")]
    pub async fn resume(&self) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Déplace la lecture à `position_msecs`.
    #[alljoyn_call(interface = "net.allplay.MediaPlayer", name = "SetPosition")]
    pub async fn set_position(&self, position_msecs: i64) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Arrête la lecture.
    #[alljoyn_call(interface = "net.allplay.MediaPlayer", name = "Stop")]
    pub async fn stop(&self) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Remplace la playlist.
    #[alljoyn_call(interface = "net.allplay.MediaPlayer", name = "UpdatePlaylist")]
    pub async fn update_playlist(
        &self,
        playlist_items: Vec<MediaItem>,
        index: i32,
        controller_type: String,
        playlist_user_data: String,
    ) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `EnabledControlsChanged`.
    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "EnabledControlsChanged")]
    pub async fn enabled_controls_changed(
        &self,
        enabled_controls: HashMap<String, bool>,
    ) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `EndOfPlayback`.
    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "EndOfPlayback")]
    pub async fn end_of_playback(&self) -> Result<Signal<'_, ()>, BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `InterruptibleChanged`.
    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "InterruptibleChanged")]
    pub async fn interruptible_changed(&self, interruptible: bool) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `LoopModeChanged`.
    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "LoopModeChanged")]
    pub async fn loop_mode_changed(&self, loop_mode: String) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `OnPlaybackError`.
    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "OnPlaybackError")]
    pub async fn on_playback_error(
        &self,
        index: i32,
        error: String,
        description: String,
    ) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `PlayStateChanged`.
    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "PlayStateChanged")]
    pub async fn play_state_changed(&self, state: PlayState) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `PlaylistChanged`.
    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "PlaylistChanged")]
    pub async fn playlist_changed(&self) -> Result<Signal<'_, ()>, BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `ShuffleModeChanged`.
    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "ShuffleModeChanged")]
    pub async fn shuffle_mode_changed(&self, shuffle_mode: String) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }
}

impl MediaPlayerClient<'_> {
    /// Crée un client pour `destination` sur le chemin média AllPlay.
    pub fn for_service<'a>(
        bus: &'a BusAttachment,
        destination: impl Into<String>,
    ) -> MediaPlayerClient<'a> {
        MediaPlayerClient::new(bus).with_destination(destination)
    }

    async fn property<T: AllJoynValue>(&self, property_name: &str) -> Result<T, BusError> {
        property::get(
            self.__alljoyn_bus,
            &self.__alljoyn_destination,
            &self.__alljoyn_path,
            self.__alljoyn_session_id,
            MEDIA_PLAYER_INTERFACE,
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
            MEDIA_PLAYER_INTERFACE,
            property_name,
            value,
        )
        .await
    }

    /// Lit la propriété `EnabledControls`.
    pub async fn enabled_controls(&self) -> Result<HashMap<String, bool>, BusError> {
        self.property("EnabledControls").await
    }

    /// Lit la propriété `Interruptible`.
    pub async fn interruptible(&self) -> Result<bool, BusError> {
        self.property("Interruptible").await
    }

    /// Lit la propriété `LoopMode`.
    pub async fn loop_mode(&self) -> Result<String, BusError> {
        self.property("LoopMode").await
    }

    /// Écrit la propriété `LoopMode`.
    pub async fn set_loop_mode(&self, mode: String) -> Result<(), BusError> {
        self.set_property("LoopMode", mode).await
    }

    /// Lit la propriété `PlayState`.
    pub async fn play_state(&self) -> Result<PlayState, BusError> {
        self.property("PlayState").await
    }

    /// Lit la propriété `ShuffleMode`.
    pub async fn shuffle_mode(&self) -> Result<String, BusError> {
        self.property("ShuffleMode").await
    }

    /// Écrit la propriété `ShuffleMode`.
    pub async fn set_shuffle_mode(&self, mode: String) -> Result<(), BusError> {
        self.set_property("ShuffleMode", mode).await
    }

    /// Lit la propriété `Version`.
    pub async fn version(&self) -> Result<u16, BusError> {
        self.property("Version").await
    }
}

/// Client de `net.allplay.ZoneManager`.
#[alljoyn_client(name = "net.allplay.MediaPlayer", path = "/net/allplay/MediaPlayer")]
pub struct ZoneManagerClient;

#[alljoyn_client_impl]
impl ZoneManagerClient {
    /// Crée une zone menée par ce lecteur avec les esclaves donnés.
    #[alljoyn_call(interface = "net.allplay.ZoneManager", name = "CreateZone")]
    pub async fn create_zone(
        &self,
        slaves: Vec<String>,
    ) -> Result<(String, i32, HashMap<String, i32>), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Définit ce lecteur comme meneur de `zone_id`.
    #[alljoyn_call(interface = "net.allplay.ZoneManager", name = "SetZoneLead")]
    pub async fn set_zone_lead(
        &self,
        zone_id: String,
        time_server_ip: String,
        time_server_port: u16,
    ) -> Result<i32, BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `EnabledChanged`.
    #[alljoyn_signal(interface = "net.allplay.ZoneManager", name = "EnabledChanged")]
    pub async fn enabled_changed(&self, enabled: bool) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `OnZoneChanged`.
    #[alljoyn_signal(interface = "net.allplay.ZoneManager", name = "OnZoneChanged")]
    pub async fn on_zone_changed(
        &self,
        zone_id: String,
        timestamp: i32,
        slaves: HashMap<String, i32>,
    ) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `PlayerReady`.
    #[alljoyn_signal(interface = "net.allplay.ZoneManager", name = "PlayerReady")]
    pub async fn player_ready(&self, resume_latency: u64) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `SlaveOutOfData`.
    #[alljoyn_signal(interface = "net.allplay.ZoneManager", name = "SlaveOutOfData")]
    pub async fn slave_out_of_data(&self) -> Result<Signal<'_, ()>, BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `SlaveState`.
    #[alljoyn_signal(interface = "net.allplay.ZoneManager", name = "SlaveState")]
    pub async fn slave_state(
        &self,
        timestamp: i32,
        state: String,
        url: String,
        start_time: u64,
        current_position: u64,
        next_stream: String,
    ) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }
}

impl ZoneManagerClient<'_> {
    /// Crée un client pour `destination` sur le chemin média AllPlay.
    pub fn for_service<'a>(
        bus: &'a BusAttachment,
        destination: impl Into<String>,
    ) -> ZoneManagerClient<'a> {
        ZoneManagerClient::new(bus).with_destination(destination)
    }

    async fn property<T: AllJoynValue>(&self, property_name: &str) -> Result<T, BusError> {
        property::get(
            self.__alljoyn_bus,
            &self.__alljoyn_destination,
            &self.__alljoyn_path,
            self.__alljoyn_session_id,
            ZONE_MANAGER_INTERFACE,
            property_name,
        )
        .await
    }

    /// Lit la propriété `Enabled`.
    pub async fn enabled(&self) -> Result<bool, BusError> {
        self.property("Enabled").await
    }

    /// Lit la propriété `Version`.
    pub async fn version(&self) -> Result<u16, BusError> {
        self.property("Version").await
    }
}

/// Client de `net.allplay.MCU`.
#[alljoyn_client(name = "net.allplay.MediaPlayer", path = "/net/allplay/MediaPlayer")]
pub struct McuClient;

#[alljoyn_client_impl]
impl McuClient {
    /// Passe au mode de boucle suivant.
    #[alljoyn_call(interface = "net.allplay.MCU", name = "AdvanceLoopMode")]
    pub async fn advance_loop_mode(&self) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Récupère l'URL de l'élément courant.
    #[alljoyn_call(interface = "net.allplay.MCU", name = "GetCurrentItemUrl")]
    pub async fn get_current_item_url(&self) -> Result<String, BusError> {
        unreachable!("généré par la macro client")
    }

    /// Lit un élément unique sans passer par la playlist.
    #[allow(clippy::too_many_arguments)]
    #[alljoyn_call(interface = "net.allplay.MCU", name = "PlayItem")]
    pub async fn play_item(
        &self,
        url: String,
        title: String,
        artist: String,
        thumbnail_url: String,
        duration: i64,
        album: String,
        genre: String,
    ) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Sélectionne une source externe.
    #[alljoyn_call(interface = "net.allplay.MCU", name = "SetExternalSource")]
    pub async fn set_external_source(
        &self,
        name: String,
        interruptible: bool,
        volume_ctrl_enabled: bool,
    ) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Bascule le mode aléatoire.
    #[alljoyn_call(interface = "net.allplay.MCU", name = "ToggleShuffleMode")]
    pub async fn toggle_shuffle_mode(&self) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }
}

impl McuClient<'_> {
    /// Crée un client pour `destination` sur le chemin média AllPlay.
    pub fn for_service<'a>(
        bus: &'a BusAttachment,
        destination: impl Into<String>,
    ) -> McuClient<'a> {
        McuClient::new(bus).with_destination(destination)
    }

    /// Lit la propriété `Version`.
    pub async fn version(&self) -> Result<u16, BusError> {
        property::get(
            self.__alljoyn_bus,
            &self.__alljoyn_destination,
            &self.__alljoyn_path,
            self.__alljoyn_session_id,
            MCU_INTERFACE,
            "Version",
        )
        .await
    }
}

/// Client de `org.alljoyn.Control.Volume`.
#[alljoyn_client(name = "net.allplay.MediaPlayer", path = "/net/allplay/MediaPlayer")]
pub struct VolumeClient;

#[alljoyn_client_impl]
impl VolumeClient {
    /// Ajuste le volume d'un delta absolu.
    #[alljoyn_call(interface = "org.alljoyn.Control.Volume", name = "AdjustVolume")]
    pub async fn adjust_volume(&self, delta: i16) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// Ajuste le volume d'un pourcentage.
    #[alljoyn_call(interface = "org.alljoyn.Control.Volume", name = "AdjustVolumePercent")]
    pub async fn adjust_volume_percent(&self, change: f64) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `EnabledChanged`.
    #[alljoyn_signal(interface = "org.alljoyn.Control.Volume", name = "EnabledChanged")]
    pub async fn enabled_changed(&self, enabled: bool) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `MuteChanged`.
    #[alljoyn_signal(interface = "org.alljoyn.Control.Volume", name = "MuteChanged")]
    pub async fn mute_changed(&self, new_mute: bool) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }

    /// S'abonne à `VolumeChanged`.
    #[alljoyn_signal(interface = "org.alljoyn.Control.Volume", name = "VolumeChanged")]
    pub async fn volume_changed(&self, new_volume: i16) -> Result<(), BusError> {
        unreachable!("généré par la macro client")
    }
}

impl VolumeClient<'_> {
    /// Crée un client pour `destination` sur le chemin média AllPlay.
    pub fn for_service<'a>(
        bus: &'a BusAttachment,
        destination: impl Into<String>,
    ) -> VolumeClient<'a> {
        VolumeClient::new(bus).with_destination(destination)
    }

    async fn property<T: AllJoynValue>(&self, property_name: &str) -> Result<T, BusError> {
        property::get(
            self.__alljoyn_bus,
            &self.__alljoyn_destination,
            &self.__alljoyn_path,
            self.__alljoyn_session_id,
            VOLUME_INTERFACE,
            property_name,
        )
        .await
    }

    /// Lit la propriété `Enabled`.
    pub async fn enabled(&self) -> Result<bool, BusError> {
        self.property("Enabled").await
    }

    /// Lit la propriété `Mute`.
    pub async fn mute(&self) -> Result<bool, BusError> {
        self.property("Mute").await
    }

    /// Écrit la propriété `Mute`.
    pub async fn set_mute(&self, muted: bool) -> Result<(), BusError> {
        property::set(
            self.__alljoyn_bus,
            &self.__alljoyn_destination,
            &self.__alljoyn_path,
            self.__alljoyn_session_id,
            VOLUME_INTERFACE,
            "Mute",
            muted,
        )
        .await
    }

    /// Lit la propriété `Volume`.
    pub async fn volume(&self) -> Result<i16, BusError> {
        self.property("Volume").await
    }

    /// Écrit la propriété `Volume`.
    pub async fn set_volume(&self, volume: i16) -> Result<(), BusError> {
        property::set(
            self.__alljoyn_bus,
            &self.__alljoyn_destination,
            &self.__alljoyn_path,
            self.__alljoyn_session_id,
            VOLUME_INTERFACE,
            "Volume",
            volume,
        )
        .await
    }

    /// Lit la propriété `VolumeRange`.
    pub async fn volume_range(&self) -> Result<VolumeRange, BusError> {
        self.property("VolumeRange").await
    }

    /// Lit la propriété `Version`.
    pub async fn version(&self) -> Result<u16, BusError> {
        self.property("Version").await
    }
}
