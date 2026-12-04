// SPDX-License-Identifier: BSL-1.0
//! Traits de logique applicative de l'endpoint média.

use std::collections::HashMap;

use allplay_client_base::types::{MediaItem, PlayState, VolumeRange, ZoneInfo};

use crate::{HandlerResult, ServiceError};

/// Logique applicative de `net.allplay.MediaPlayer`.
///
/// Toutes les méthodes ont une implémentation par défaut qui renvoie
/// [`ServiceError::not_supported`]. Un device n'a donc qu'à redéfinir les
/// opérations qu'il prend réellement en charge.
pub trait MediaPlayerHandler {
    /// `ForcedPrevious` : revient à l'élément précédent sans condition.
    async fn forced_previous(&self) -> HandlerResult<()> {
        Err(ServiceError::not_supported("MediaPlayer.ForcedPrevious"))
    }

    /// `GetPlayerInfo` : nom affiché, capacités, volume maximal et zone.
    async fn get_player_info(&self) -> HandlerResult<(String, Vec<String>, i32, ZoneInfo)> {
        Err(ServiceError::not_supported("MediaPlayer.GetPlayerInfo"))
    }

    /// `GetPlaylist` : éléments, type de contrôleur et données utilisateur.
    async fn get_playlist(&self) -> HandlerResult<(Vec<MediaItem>, String, String)> {
        Err(ServiceError::not_supported("MediaPlayer.GetPlaylist"))
    }

    /// `GetPlaylistInfo` : type de contrôleur et données utilisateur.
    async fn get_playlist_info(&self) -> HandlerResult<(String, String)> {
        Err(ServiceError::not_supported("MediaPlayer.GetPlaylistInfo"))
    }

    /// `Next` : passe à l'élément suivant.
    async fn next(&self) -> HandlerResult<()> {
        Err(ServiceError::not_supported("MediaPlayer.Next"))
    }

    /// `Pause` : met la lecture en pause.
    async fn pause(&self) -> HandlerResult<()> {
        Err(ServiceError::not_supported("MediaPlayer.Pause"))
    }

    /// `Play` : démarre la lecture à un index et une position donnés.
    async fn play(
        &self,
        item_index: i32,
        start_position_msecs: i64,
        pause_state_only: bool,
    ) -> HandlerResult<()> {
        let _ = (item_index, start_position_msecs, pause_state_only);
        Err(ServiceError::not_supported("MediaPlayer.Play"))
    }

    /// `Previous` : revient à l'élément précédent.
    async fn previous(&self) -> HandlerResult<()> {
        Err(ServiceError::not_supported("MediaPlayer.Previous"))
    }

    /// `Resume` : reprend la lecture.
    async fn resume(&self) -> HandlerResult<()> {
        Err(ServiceError::not_supported("MediaPlayer.Resume"))
    }

    /// `SetPosition` : déplace la lecture.
    async fn set_position(&self, position_msecs: i64) -> HandlerResult<()> {
        let _ = position_msecs;
        Err(ServiceError::not_supported("MediaPlayer.SetPosition"))
    }

    /// `Stop` : arrête la lecture.
    async fn stop(&self) -> HandlerResult<()> {
        Err(ServiceError::not_supported("MediaPlayer.Stop"))
    }

    /// `UpdatePlaylist` : remplace la playlist courante.
    async fn update_playlist(
        &self,
        playlist_items: Vec<MediaItem>,
        index: i32,
        controller_type: String,
        playlist_user_data: String,
    ) -> HandlerResult<()> {
        let _ = (playlist_items, index, controller_type, playlist_user_data);
        Err(ServiceError::not_supported("MediaPlayer.UpdatePlaylist"))
    }

    /// Propriété `EnabledControls` (`a{sb}`, lecture seule).
    async fn enabled_controls(&self) -> HandlerResult<HashMap<String, bool>> {
        Err(ServiceError::not_supported("MediaPlayer.EnabledControls"))
    }

    /// Propriété `Interruptible` (`b`, lecture seule).
    async fn interruptible(&self) -> HandlerResult<bool> {
        Err(ServiceError::not_supported("MediaPlayer.Interruptible"))
    }

    /// Propriété `LoopMode` (`s`, lecture/écriture).
    async fn loop_mode(&self) -> HandlerResult<String> {
        Err(ServiceError::not_supported("MediaPlayer.LoopMode"))
    }

    /// Écrit la propriété `LoopMode`.
    async fn set_loop_mode(&self, mode: String) -> HandlerResult<()> {
        let _ = mode;
        Err(ServiceError::not_supported("MediaPlayer.LoopMode"))
    }

    /// Propriété `PlayState` (`(sxuuuiia(ssssxsssa{ss}a{sv}v))`, lecture seule).
    async fn play_state(&self) -> HandlerResult<PlayState> {
        Err(ServiceError::not_supported("MediaPlayer.PlayState"))
    }

    /// Propriété `ShuffleMode` (`s`, lecture/écriture).
    async fn shuffle_mode(&self) -> HandlerResult<String> {
        Err(ServiceError::not_supported("MediaPlayer.ShuffleMode"))
    }

    /// Écrit la propriété `ShuffleMode`.
    async fn set_shuffle_mode(&self, mode: String) -> HandlerResult<()> {
        let _ = mode;
        Err(ServiceError::not_supported("MediaPlayer.ShuffleMode"))
    }

    /// Propriété `Version` (`q`, lecture seule).
    async fn version(&self) -> HandlerResult<u16> {
        Err(ServiceError::not_supported("MediaPlayer.Version"))
    }
}

/// Logique applicative de `net.allplay.ZoneManager`.
pub trait ZoneManagerHandler {
    /// `CreateZone` : crée une zone autour de ce lecteur.
    async fn create_zone(
        &self,
        slaves: Vec<String>,
    ) -> HandlerResult<(String, i32, HashMap<String, i32>)> {
        let _ = slaves;
        Err(ServiceError::not_supported("ZoneManager.CreateZone"))
    }

    /// `SetZoneLead` : place ce lecteur à la tête d'une zone.
    async fn set_zone_lead(
        &self,
        zone_id: String,
        time_server_ip: String,
        time_server_port: u16,
    ) -> HandlerResult<i32> {
        let _ = (zone_id, time_server_ip, time_server_port);
        Err(ServiceError::not_supported("ZoneManager.SetZoneLead"))
    }

    /// Propriété `Enabled` (`b`, lecture seule).
    async fn enabled(&self) -> HandlerResult<bool> {
        Err(ServiceError::not_supported("ZoneManager.Enabled"))
    }

    /// Propriété `Version` (`q`, lecture seule).
    async fn version(&self) -> HandlerResult<u16> {
        Err(ServiceError::not_supported("ZoneManager.Version"))
    }
}

/// Logique applicative de `net.allplay.MCU`.
pub trait McuHandler {
    /// `AdvanceLoopMode` : passe au mode de boucle suivant.
    async fn advance_loop_mode(&self) -> HandlerResult<()> {
        Err(ServiceError::not_supported("MCU.AdvanceLoopMode"))
    }

    /// `GetCurrentItemUrl` : URL de l'élément courant.
    async fn get_current_item_url(&self) -> HandlerResult<String> {
        Err(ServiceError::not_supported("MCU.GetCurrentItemUrl"))
    }

    /// `PlayItem` : lit un élément unique sans passer par la playlist.
    #[allow(clippy::too_many_arguments)]
    async fn play_item(
        &self,
        url: String,
        title: String,
        artist: String,
        thumbnail_url: String,
        duration: i64,
        album: String,
        genre: String,
    ) -> HandlerResult<()> {
        let _ = (url, title, artist, thumbnail_url, duration, album, genre);
        Err(ServiceError::not_supported("MCU.PlayItem"))
    }

    /// `SetExternalSource` : sélectionne une source externe.
    async fn set_external_source(
        &self,
        name: String,
        interruptible: bool,
        volume_ctrl_enabled: bool,
    ) -> HandlerResult<()> {
        let _ = (name, interruptible, volume_ctrl_enabled);
        Err(ServiceError::not_supported("MCU.SetExternalSource"))
    }

    /// `ToggleShuffleMode` : bascule le mode aléatoire.
    async fn toggle_shuffle_mode(&self) -> HandlerResult<()> {
        Err(ServiceError::not_supported("MCU.ToggleShuffleMode"))
    }

    /// Propriété `Version` (`q`, lecture seule).
    async fn version(&self) -> HandlerResult<u16> {
        Err(ServiceError::not_supported("MCU.Version"))
    }
}

/// Logique applicative de `org.alljoyn.Control.Volume`.
pub trait VolumeHandler {
    /// `AdjustVolume` : ajuste le volume d'un delta absolu.
    async fn adjust_volume(&self, delta: i16) -> HandlerResult<()> {
        let _ = delta;
        Err(ServiceError::not_supported("Volume.AdjustVolume"))
    }

    /// `AdjustVolumePercent` : ajuste le volume d'un pourcentage.
    async fn adjust_volume_percent(&self, change: f64) -> HandlerResult<()> {
        let _ = change;
        Err(ServiceError::not_supported("Volume.AdjustVolumePercent"))
    }

    /// Propriété `Enabled` (`b`, lecture seule).
    async fn enabled(&self) -> HandlerResult<bool> {
        Err(ServiceError::not_supported("Volume.Enabled"))
    }

    /// Propriété `Mute` (`b`, lecture/écriture).
    async fn mute(&self) -> HandlerResult<bool> {
        Err(ServiceError::not_supported("Volume.Mute"))
    }

    /// Écrit la propriété `Mute`.
    async fn set_mute(&self, muted: bool) -> HandlerResult<()> {
        let _ = muted;
        Err(ServiceError::not_supported("Volume.Mute"))
    }

    /// Propriété `Version` (`q`, lecture seule).
    async fn version(&self) -> HandlerResult<u16> {
        Err(ServiceError::not_supported("Volume.Version"))
    }

    /// Propriété `Volume` (`n`, lecture/écriture).
    async fn volume(&self) -> HandlerResult<i16> {
        Err(ServiceError::not_supported("Volume.Volume"))
    }

    /// Écrit la propriété `Volume`.
    async fn set_volume(&self, volume: i16) -> HandlerResult<()> {
        let _ = volume;
        Err(ServiceError::not_supported("Volume.Volume"))
    }

    /// Propriété `VolumeRange` (`(nnn)`, lecture seule).
    async fn volume_range(&self) -> HandlerResult<VolumeRange> {
        Err(ServiceError::not_supported("Volume.VolumeRange"))
    }
}
