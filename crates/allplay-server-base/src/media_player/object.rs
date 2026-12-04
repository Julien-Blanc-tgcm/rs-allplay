// SPDX-License-Identifier: BSL-1.0
//! Objet AllJoyn `/net/allplay/MediaPlayer`.
//!
//! Les quatre interfaces de l'endpoint média partagent le même objet. Elles
//! sont donc regroupées dans une seule structure annotée par la macro de
//! service : l'introspection, le répartiteur et l'annonce `About` décrivent
//! exactement le même objet.
//!
//! Les propriétés homonymes (`Version`, `Enabled`) conservent leur nom AllJoyn
//! mais reçoivent des méthodes Rust distinctes ; la macro préfixe également les
//! émetteurs `PropertiesChanged` par le nom de l'interface.

use std::collections::HashMap;

use alljoyn::{alljoyn_service, alljoyn_service_impl, BusAttachment, BusError};
use allplay_client_base::types::{MediaItem, PlayState, VolumeRange, ZoneInfo};

use crate::media_player::{McuHandler, MediaPlayerHandler, VolumeHandler, ZoneManagerHandler};

/// Objet `/net/allplay/MediaPlayer` et ses quatre interfaces.
///
/// Cette structure est le point d'accès aux émetteurs de signaux et de
/// `PropertiesChanged` générés par la macro. Utilisez
/// [`crate::MediaPlayerService::media_player`] pour en obtenir une instance.
#[alljoyn_service(name = "net.allplay.MediaPlayer", path = "/net/allplay/MediaPlayer")]
pub struct MediaPlayerObject<'a, H> {
    handler: &'a H,
}

impl<'a, H> MediaPlayerObject<'a, H> {
    pub(crate) fn new(handler: &'a H) -> Self {
        Self { handler }
    }
}

#[alljoyn_service_impl]
impl<'a, H> MediaPlayerObject<'a, H>
where
    H: MediaPlayerHandler + ZoneManagerHandler + McuHandler + VolumeHandler,
{
    // ------------------------------------------------------------------
    // net.allplay.MediaPlayer
    // ------------------------------------------------------------------

    #[alljoyn_method(interface = "net.allplay.MediaPlayer", name = "ForcedPrevious")]
    async fn forced_previous(&self) -> Result<(), String> {
        MediaPlayerHandler::forced_previous(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(
        interface = "net.allplay.MediaPlayer",
        name = "GetPlayerInfo",
        out_names("displayName", "capabilities", "maximumVolume", "zoneInfo")
    )]
    async fn get_player_info(&self) -> Result<(String, Vec<String>, i32, ZoneInfo), String> {
        MediaPlayerHandler::get_player_info(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(
        interface = "net.allplay.MediaPlayer",
        name = "GetPlaylist",
        out_names("items", "controllerType", "playlistUserData")
    )]
    async fn get_playlist(&self) -> Result<(Vec<MediaItem>, String, String), String> {
        MediaPlayerHandler::get_playlist(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(
        interface = "net.allplay.MediaPlayer",
        name = "GetPlaylistInfo",
        out_names("controllerType", "playlistUserData")
    )]
    async fn get_playlist_info(&self) -> Result<(String, String), String> {
        MediaPlayerHandler::get_playlist_info(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.MediaPlayer", name = "Next")]
    async fn next(&self) -> Result<(), String> {
        MediaPlayerHandler::next(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.MediaPlayer", name = "Pause")]
    async fn pause(&self) -> Result<(), String> {
        MediaPlayerHandler::pause(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.MediaPlayer", name = "Play")]
    async fn play(
        &self,
        #[alljoyn_arg(name = "itemIndex")] item_index: i32,
        #[alljoyn_arg(name = "startPositionMsecs")] start_position_msecs: i64,
        #[alljoyn_arg(name = "pauseStateOnly")] pause_state_only: bool,
    ) -> Result<(), String> {
        MediaPlayerHandler::play(
            self.handler,
            item_index,
            start_position_msecs,
            pause_state_only,
        )
        .await
        .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.MediaPlayer", name = "Previous")]
    async fn previous(&self) -> Result<(), String> {
        MediaPlayerHandler::previous(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.MediaPlayer", name = "Resume")]
    async fn resume(&self) -> Result<(), String> {
        MediaPlayerHandler::resume(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.MediaPlayer", name = "SetPosition")]
    async fn set_position(
        &self,
        #[alljoyn_arg(name = "positionMsecs")] position_msecs: i64,
    ) -> Result<(), String> {
        MediaPlayerHandler::set_position(self.handler, position_msecs)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.MediaPlayer", name = "Stop")]
    async fn stop(&self) -> Result<(), String> {
        MediaPlayerHandler::stop(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.MediaPlayer", name = "UpdatePlaylist")]
    async fn update_playlist(
        &self,
        #[alljoyn_arg(name = "playlistItems")] playlist_items: Vec<MediaItem>,
        #[alljoyn_arg(name = "index")] index: i32,
        #[alljoyn_arg(name = "controllerType")] controller_type: String,
        #[alljoyn_arg(name = "playlistUserData")] playlist_user_data: String,
    ) -> Result<(), String> {
        MediaPlayerHandler::update_playlist(
            self.handler,
            playlist_items,
            index,
            controller_type,
            playlist_user_data,
        )
        .await
        .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.MediaPlayer", name = "EnabledControls")]
    async fn enabled_controls(&self) -> Result<HashMap<String, bool>, String> {
        MediaPlayerHandler::enabled_controls(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.MediaPlayer", name = "Interruptible")]
    async fn interruptible(&self) -> Result<bool, String> {
        MediaPlayerHandler::interruptible(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.MediaPlayer", name = "LoopMode")]
    async fn loop_mode(&self) -> Result<String, String> {
        MediaPlayerHandler::loop_mode(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.MediaPlayer", name = "LoopMode")]
    async fn set_loop_mode(&self, value: String) -> Result<(), String> {
        MediaPlayerHandler::set_loop_mode(self.handler, value)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.MediaPlayer", name = "PlayState")]
    async fn play_state(&self) -> Result<PlayState, String> {
        MediaPlayerHandler::play_state(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.MediaPlayer", name = "ShuffleMode")]
    async fn shuffle_mode(&self) -> Result<String, String> {
        MediaPlayerHandler::shuffle_mode(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.MediaPlayer", name = "ShuffleMode")]
    async fn set_shuffle_mode(&self, value: String) -> Result<(), String> {
        MediaPlayerHandler::set_shuffle_mode(self.handler, value)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.MediaPlayer", name = "Version")]
    async fn media_player_version(&self) -> Result<u16, String> {
        MediaPlayerHandler::version(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "EnabledControlsChanged")]
    pub async fn emit_media_player_enabled_controls_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "enabledControls")] enabled_controls: HashMap<String, bool>,
    ) -> Result<(), BusError> {
        let _ = (bus, enabled_controls);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "EndOfPlayback")]
    pub async fn emit_media_player_end_of_playback(
        &self,
        bus: &BusAttachment,
    ) -> Result<(), BusError> {
        let _ = bus;
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "InterruptibleChanged")]
    pub async fn emit_media_player_interruptible_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "interruptible")] interruptible: bool,
    ) -> Result<(), BusError> {
        let _ = (bus, interruptible);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "LoopModeChanged")]
    pub async fn emit_media_player_loop_mode_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "loopMode")] loop_mode: String,
    ) -> Result<(), BusError> {
        let _ = (bus, loop_mode);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "OnPlaybackError")]
    pub async fn emit_media_player_on_playback_error(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "index")] index: i32,
        #[alljoyn_arg(name = "error")] error: String,
        #[alljoyn_arg(name = "description")] description: String,
    ) -> Result<(), BusError> {
        let _ = (bus, index, error, description);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "PlayStateChanged")]
    pub async fn emit_media_player_play_state_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "state")] state: PlayState,
    ) -> Result<(), BusError> {
        let _ = (bus, state);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "PlaylistChanged")]
    pub async fn emit_media_player_playlist_changed(
        &self,
        bus: &BusAttachment,
    ) -> Result<(), BusError> {
        let _ = bus;
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.MediaPlayer", name = "ShuffleModeChanged")]
    pub async fn emit_media_player_shuffle_mode_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "shuffleMode")] shuffle_mode: String,
    ) -> Result<(), BusError> {
        let _ = (bus, shuffle_mode);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    // ------------------------------------------------------------------
    // net.allplay.ZoneManager
    // ------------------------------------------------------------------

    #[alljoyn_method(
        interface = "net.allplay.ZoneManager",
        name = "CreateZone",
        out_names("zoneId", "timestamp", "slaves")
    )]
    async fn create_zone(
        &self,
        #[alljoyn_arg(name = "slaves")] slaves: Vec<String>,
    ) -> Result<(String, i32, HashMap<String, i32>), String> {
        ZoneManagerHandler::create_zone(self.handler, slaves)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(
        interface = "net.allplay.ZoneManager",
        name = "SetZoneLead",
        out_names("timestamp")
    )]
    async fn set_zone_lead(
        &self,
        #[alljoyn_arg(name = "zoneId")] zone_id: String,
        #[alljoyn_arg(name = "timeServerIp")] time_server_ip: String,
        #[alljoyn_arg(name = "timeServerPort")] time_server_port: u16,
    ) -> Result<i32, String> {
        ZoneManagerHandler::set_zone_lead(self.handler, zone_id, time_server_ip, time_server_port)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.ZoneManager", name = "Enabled")]
    async fn zone_manager_enabled(&self) -> Result<bool, String> {
        ZoneManagerHandler::enabled(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.ZoneManager", name = "Version")]
    async fn zone_manager_version(&self) -> Result<u16, String> {
        ZoneManagerHandler::version(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_signal(interface = "net.allplay.ZoneManager", name = "EnabledChanged")]
    pub async fn emit_zone_manager_enabled_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "enabled")] enabled: bool,
    ) -> Result<(), BusError> {
        let _ = (bus, enabled);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.ZoneManager", name = "OnZoneChanged")]
    pub async fn emit_zone_manager_on_zone_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "zoneId")] zone_id: String,
        #[alljoyn_arg(name = "timestamp")] timestamp: i32,
        #[alljoyn_arg(name = "slaves")] slaves: HashMap<String, i32>,
    ) -> Result<(), BusError> {
        let _ = (bus, zone_id, timestamp, slaves);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.ZoneManager", name = "PlayerReady")]
    pub async fn emit_zone_manager_player_ready(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "resumeLatency")] resume_latency: u64,
    ) -> Result<(), BusError> {
        let _ = (bus, resume_latency);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.ZoneManager", name = "SlaveOutOfData")]
    pub async fn emit_zone_manager_slave_out_of_data(
        &self,
        bus: &BusAttachment,
    ) -> Result<(), BusError> {
        let _ = bus;
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "net.allplay.ZoneManager", name = "SlaveState")]
    #[allow(clippy::too_many_arguments)]
    pub async fn emit_zone_manager_slave_state(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "timestamp")] timestamp: i32,
        #[alljoyn_arg(name = "state")] state: String,
        #[alljoyn_arg(name = "url")] url: String,
        #[alljoyn_arg(name = "startTime")] start_time: u64,
        #[alljoyn_arg(name = "currentPosition")] current_position: u64,
        #[alljoyn_arg(name = "nextStream")] next_stream: String,
    ) -> Result<(), BusError> {
        let _ = (
            bus,
            timestamp,
            state,
            url,
            start_time,
            current_position,
            next_stream,
        );
        unreachable!("la macro génère le corps de l'émetteur")
    }

    // ------------------------------------------------------------------
    // net.allplay.MCU
    // ------------------------------------------------------------------

    #[alljoyn_method(interface = "net.allplay.MCU", name = "AdvanceLoopMode")]
    async fn advance_loop_mode(&self) -> Result<(), String> {
        McuHandler::advance_loop_mode(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(
        interface = "net.allplay.MCU",
        name = "GetCurrentItemUrl",
        out_names("url")
    )]
    async fn get_current_item_url(&self) -> Result<String, String> {
        McuHandler::get_current_item_url(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.MCU", name = "PlayItem")]
    #[allow(clippy::too_many_arguments)]
    async fn play_item(
        &self,
        #[alljoyn_arg(name = "url")] url: String,
        #[alljoyn_arg(name = "title")] title: String,
        #[alljoyn_arg(name = "artist")] artist: String,
        #[alljoyn_arg(name = "thumbnailUrl")] thumbnail_url: String,
        #[alljoyn_arg(name = "duration")] duration: i64,
        #[alljoyn_arg(name = "album")] album: String,
        #[alljoyn_arg(name = "genre")] genre: String,
    ) -> Result<(), String> {
        McuHandler::play_item(
            self.handler,
            url,
            title,
            artist,
            thumbnail_url,
            duration,
            album,
            genre,
        )
        .await
        .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.MCU", name = "SetExternalSource")]
    async fn set_external_source(
        &self,
        #[alljoyn_arg(name = "name")] name: String,
        #[alljoyn_arg(name = "interruptible")] interruptible: bool,
        #[alljoyn_arg(name = "volumeCtrlEnabled")] volume_ctrl_enabled: bool,
    ) -> Result<(), String> {
        McuHandler::set_external_source(self.handler, name, interruptible, volume_ctrl_enabled)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "net.allplay.MCU", name = "ToggleShuffleMode")]
    async fn toggle_shuffle_mode(&self) -> Result<(), String> {
        McuHandler::toggle_shuffle_mode(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "net.allplay.MCU", name = "Version")]
    async fn mcu_version(&self) -> Result<u16, String> {
        McuHandler::version(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    // ------------------------------------------------------------------
    // org.alljoyn.Control.Volume
    // ------------------------------------------------------------------

    #[alljoyn_method(interface = "org.alljoyn.Control.Volume", name = "AdjustVolume")]
    async fn adjust_volume(&self, #[alljoyn_arg(name = "delta")] delta: i16) -> Result<(), String> {
        VolumeHandler::adjust_volume(self.handler, delta)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_method(interface = "org.alljoyn.Control.Volume", name = "AdjustVolumePercent")]
    async fn adjust_volume_percent(
        &self,
        #[alljoyn_arg(name = "change")] change: f64,
    ) -> Result<(), String> {
        VolumeHandler::adjust_volume_percent(self.handler, change)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "org.alljoyn.Control.Volume", name = "Enabled")]
    async fn volume_enabled(&self) -> Result<bool, String> {
        VolumeHandler::enabled(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "org.alljoyn.Control.Volume", name = "Mute")]
    async fn mute(&self) -> Result<bool, String> {
        VolumeHandler::mute(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "org.alljoyn.Control.Volume", name = "Mute")]
    async fn set_mute(&self, value: bool) -> Result<(), String> {
        VolumeHandler::set_mute(self.handler, value)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "org.alljoyn.Control.Volume", name = "Version")]
    async fn volume_version(&self) -> Result<u16, String> {
        VolumeHandler::version(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "org.alljoyn.Control.Volume", name = "Volume")]
    async fn volume(&self) -> Result<i16, String> {
        VolumeHandler::volume(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "org.alljoyn.Control.Volume", name = "Volume")]
    async fn set_volume(&self, value: i16) -> Result<(), String> {
        VolumeHandler::set_volume(self.handler, value)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_property(interface = "org.alljoyn.Control.Volume", name = "VolumeRange")]
    async fn volume_range(&self) -> Result<VolumeRange, String> {
        VolumeHandler::volume_range(self.handler)
            .await
            .map_err(|error| error.to_string())
    }

    #[alljoyn_signal(interface = "org.alljoyn.Control.Volume", name = "EnabledChanged")]
    pub async fn emit_volume_enabled_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "enabled")] enabled: bool,
    ) -> Result<(), BusError> {
        let _ = (bus, enabled);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "org.alljoyn.Control.Volume", name = "MuteChanged")]
    pub async fn emit_volume_mute_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "newMute")] new_mute: bool,
    ) -> Result<(), BusError> {
        let _ = (bus, new_mute);
        unreachable!("la macro génère le corps de l'émetteur")
    }

    #[alljoyn_signal(interface = "org.alljoyn.Control.Volume", name = "VolumeChanged")]
    pub async fn emit_volume_volume_changed(
        &self,
        bus: &BusAttachment,
        #[alljoyn_arg(name = "newVolume")] new_volume: i16,
    ) -> Result<(), BusError> {
        let _ = (bus, new_volume);
        unreachable!("la macro génère le corps de l'émetteur")
    }
}
