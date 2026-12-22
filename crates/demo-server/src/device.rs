// SPDX-License-Identifier: BSL-1.0
//! Lecteur AllPlay factice : état et handlers des sept interfaces.
//!
//! Le lecteur ne joue aucun son. Il expose néanmoins un endpoint média
//! complet pour être découvert comme un vrai lecteur, et il conserve un état de
//! zone minimal alimenté par `CreateZone` et `SetZoneLead`. Toutes les méthodes
//! sont tracées ; les méthodes média non essentielles se contentent de
//! répondre succès pour ne pas bloquer un contrôleur.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use tokio::sync::mpsc;

use allplay_server_base::alljoyn::AllJoynVariant;
use allplay_server_base::allplay_client_base::types::{
    BatteryState, BluetoothState, FirmwareUpdateStatus, MediaItem, PlayState, VolumeRange, ZoneInfo,
};
use allplay_server_base::{
    BluetoothControlHandler, FirmwareHandler, HandlerResult, McuHandler, McuSystemHandler,
    MediaPlayerHandler, ServiceError, VolumeHandler, ZoneManagerHandler,
};

use crate::cli::{short_token, SetZoneLeadMode};
use crate::trace::Tracer;

/// Rôle local dans la zone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ZoneRole {
    /// Ce lecteur est le meneur de la zone.
    LocalLead,
    /// Ce lecteur est esclave ; la chaîne est l'identifiant de device du
    /// meneur, tel que le renvoie `GetPlayerInfo` sur un lecteur réel.
    RemoteSlave(String),
}

/// Photographie de l'état de zone, utilisée par la console.
#[derive(Debug, Clone)]
pub struct ZoneSnapshot {
    /// Identifiant de zone.
    pub zone_id: String,
    /// Horodatage associé à la zone.
    pub timestamp: i32,
    /// Rôle local.
    pub role: ZoneRole,
    /// Horodatages des esclaves quand ce lecteur est meneur.
    pub slaves: HashMap<String, i32>,
}

/// Événements qu'un handler demande au serveur d'émettre sur le bus.
///
/// Les handlers ne reçoivent pas le [`BusAttachment`](allplay_server_base::alljoyn::BusAttachment) :
/// la boucle principale reste seule propriétaire du bus et émet les signaux.
#[derive(Debug)]
pub enum DeviceEvent {
    /// Une zone locale vient d'être créée ; il faut contacter les esclaves.
    ZoneCreated {
        /// Identifiant de la nouvelle zone.
        zone_id: String,
        /// Horodatage local.
        timestamp: i32,
        /// Esclaves demandés.
        slaves: HashMap<String, i32>,
    },
}

#[derive(Debug, Clone)]
struct ZoneState {
    zone_id: String,
    timestamp: i32,
    role: ZoneRole,
    slaves: HashMap<String, i32>,
}

impl ZoneState {
    fn new(zone_id: String) -> Self {
        Self {
            zone_id,
            timestamp: 0,
            role: ZoneRole::LocalLead,
            slaves: HashMap::new(),
        }
    }
}

#[derive(Debug)]
struct DeviceState {
    zone: ZoneState,
    loop_mode: String,
    shuffle_mode: String,
    play_state: String,
    position_ms: i64,
    current_index: i32,
    next_index: i32,
    media_items: Vec<MediaItem>,
    volume: i16,
    mute: bool,
    interruptible: bool,
    current_sender: Option<String>,
    resolved_sender: Option<String>,
    set_zone_lead_mode: SetZoneLeadMode,
    /// Valeur forcée renvoyée par `SetZoneLead` ; `None` utilise l'horloge.
    zone_lead_return: Option<i32>,
}

impl DeviceState {
    fn new(zone_id: String, set_zone_lead_mode: SetZoneLeadMode) -> Self {
        Self {
            zone: ZoneState::new(zone_id),
            loop_mode: "NONE".to_owned(),
            shuffle_mode: "LINEAR".to_owned(),
            play_state: "STOPPED".to_owned(),
            position_ms: 0,
            current_index: -1,
            next_index: -1,
            media_items: Vec::new(),
            volume: 50,
            mute: false,
            interruptible: true,
            current_sender: None,
            resolved_sender: None,
            set_zone_lead_mode,
            zone_lead_return: None,
        }
    }
}

struct DeviceInner {
    display_name: String,
    device_id: String,
    service_name: String,
    state: Mutex<DeviceState>,
    events: mpsc::UnboundedSender<DeviceEvent>,
    tracer: Tracer,
}

/// Lecteur AllPlay factice partagé par les endpoints média et système.
///
/// Le clone est superficiel : tous les clones partagent le même état et le même
/// canal d'événements. Cela permet d'enregistrer le même device sur les deux
/// endpoints AllPlay tout en gardant un état unique.
#[derive(Clone)]
pub struct Device {
    inner: Arc<DeviceInner>,
}

impl Device {
    /// Construit un lecteur factice.
    pub fn new(
        display_name: String,
        device_id: String,
        service_name: String,
        zone_id: String,
        set_zone_lead_mode: SetZoneLeadMode,
        events: mpsc::UnboundedSender<DeviceEvent>,
        tracer: Tracer,
    ) -> Self {
        Self {
            inner: Arc::new(DeviceInner {
                display_name,
                device_id,
                service_name,
                state: Mutex::new(DeviceState::new(zone_id, set_zone_lead_mode)),
                events,
                tracer,
            }),
        }
    }

    /// Nom affiché du lecteur.
    pub fn display_name(&self) -> &str {
        &self.inner.display_name
    }

    /// Identifiant de device stable.
    pub fn device_id(&self) -> &str {
        &self.inner.device_id
    }

    /// Nom de service bien connu du endpoint média.
    pub fn service_name(&self) -> &str {
        &self.inner.service_name
    }

    /// Retourne une photographie de l'état de zone.
    pub fn zone_snapshot(&self) -> ZoneSnapshot {
        let state = self.lock();
        ZoneSnapshot {
            zone_id: state.zone.zone_id.clone(),
            timestamp: state.zone.timestamp,
            role: state.zone.role.clone(),
            slaves: state.zone.slaves.clone(),
        }
    }

    /// Mémorise l'expéditeur du message en cours de répartition.
    ///
    /// Les traits de handler ne reçoivent pas les en-têtes AllJoyn ; la boucle
    /// principale dépose donc ici le nom unique de l'appelant et, si possible,
    /// son nom de service bien connu résolu.
    pub fn set_current_sender(&self, sender: Option<String>, resolved: Option<String>) {
        let mut state = self.lock();
        state.current_sender = sender;
        state.resolved_sender = resolved;
    }

    /// Enregistre une zone dont ce lecteur est le meneur.
    pub fn begin_local_zone(&self, zone_id: String, timestamp: i32, slaves: HashMap<String, i32>) {
        let mut state = self.lock();
        state.zone = ZoneState {
            zone_id,
            timestamp,
            role: ZoneRole::LocalLead,
            slaves,
        };
    }

    /// Enregistre une zone distante dont ce lecteur est esclave.
    /// Passe ce lecteur esclave d'une zone distante.
    ///
    /// `lead` doit être l'identifiant de device du meneur : c'est la valeur que
    /// renvoie `GetPlayerInfo` sur un vrai esclave.
    pub fn begin_remote_zone(&self, zone_id: String, lead: String, timestamp: i32) {
        let mut state = self.lock();
        state.zone = ZoneState {
            zone_id,
            timestamp,
            role: ZoneRole::RemoteSlave(lead),
            slaves: HashMap::new(),
        };
    }

    /// Remplace les horodatages des esclaves connus.
    pub fn update_slave_timestamps(&self, timestamps: &HashMap<String, i32>) {
        let mut state = self.lock();
        if matches!(state.zone.role, ZoneRole::LocalLead) {
            state.zone.slaves.extend(
                timestamps
                    .iter()
                    .map(|(name, stamp)| (name.clone(), *stamp)),
            );
        }
    }

    /// Réinitialise l'état de zone avec un nouvel identifiant autonome.
    pub fn reset_zone(&self, zone_id: String) {
        let mut state = self.lock();
        state.zone = ZoneState::new(zone_id);
    }

    /// Change l'interprétation de `SetZoneLead`.
    pub fn set_zone_lead_mode(&self, mode: SetZoneLeadMode) {
        self.lock().set_zone_lead_mode = mode;
    }

    /// Interprétation courante de `SetZoneLead`.
    pub fn zone_lead_mode(&self) -> SetZoneLeadMode {
        self.lock().set_zone_lead_mode
    }

    /// Force la valeur renvoyée par `SetZoneLead` (et retenue comme
    /// horodatage local). `None` rétablit l'horloge courante.
    pub fn set_zone_lead_return(&self, value: Option<i32>) {
        self.lock().zone_lead_return = value;
    }

    /// Valeur forcée de `SetZoneLead`, si elle est définie.
    pub fn zone_lead_return(&self) -> Option<i32> {
        self.lock().zone_lead_return
    }

    /// Horodatage courant, en millisecondes depuis l'époque Unix, tronqué en
    /// `i32` comme le champ AllPlay.
    fn now_timestamp(&self) -> i32 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_millis() as i32)
            .unwrap_or(0)
    }

    fn lock(&self) -> MutexGuard<'_, DeviceState> {
        self.inner
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl MediaPlayerHandler for Device {
    async fn forced_previous(&self) -> HandlerResult<()> {
        self.inner.tracer.handler("MediaPlayer.ForcedPrevious", "");
        Ok(())
    }

    async fn get_player_info(&self) -> HandlerResult<(String, Vec<String>, i32, ZoneInfo)> {
        let state = self.lock();
        let lead_player = match &state.zone.role {
            ZoneRole::LocalLead => AllJoynVariant::new(state.zone.slaves.clone()),
            ZoneRole::RemoteSlave(lead) => AllJoynVariant::new(lead.clone()),
        }
        .map_err(ServiceError::new)?;
        self.inner.tracer.handler(
            "MediaPlayer.GetPlayerInfo",
            &format!(
                "zone={}, rôle={:?}, esclaves={:?}",
                state.zone.zone_id, state.zone.role, state.zone.slaves
            ),
        );
        Ok((
            self.inner.display_name.clone(),
            vec!["audio".to_owned(), "supportsPartyMode".to_owned()],
            100,
            ZoneInfo {
                zone_id: state.zone.zone_id.clone(),
                timestamp: state.zone.timestamp,
                lead_player,
            },
        ))
    }

    async fn get_playlist(&self) -> HandlerResult<(Vec<MediaItem>, String, String)> {
        let state = self.lock();
        self.inner.tracer.handler(
            "MediaPlayer.GetPlaylist",
            &format!("{} élément(s)", state.media_items.len()),
        );
        Ok((
            state.media_items.clone(),
            "demo-server".to_owned(),
            String::new(),
        ))
    }

    async fn get_playlist_info(&self) -> HandlerResult<(String, String)> {
        self.inner.tracer.handler("MediaPlayer.GetPlaylistInfo", "");
        Ok(("demo-server".to_owned(), String::new()))
    }

    async fn next(&self) -> HandlerResult<()> {
        self.inner.tracer.handler("MediaPlayer.Next", "");
        Ok(())
    }

    async fn pause(&self) -> HandlerResult<()> {
        self.inner.tracer.handler("MediaPlayer.Pause", "");
        self.lock().play_state = "PAUSED".to_owned();
        Ok(())
    }

    async fn play(
        &self,
        item_index: i32,
        start_position_msecs: i64,
        pause_state_only: bool,
    ) -> HandlerResult<()> {
        self.inner.tracer.handler(
            "MediaPlayer.Play",
            &format!(
                "item={item_index}, position={start_position_msecs}, pause_seulement={pause_state_only}"
            ),
        );
        let mut state = self.lock();
        state.current_index = item_index;
        state.position_ms = start_position_msecs;
        state.play_state = if pause_state_only {
            "PAUSED".to_owned()
        } else {
            "PLAYING".to_owned()
        };
        Ok(())
    }

    async fn previous(&self) -> HandlerResult<()> {
        self.inner.tracer.handler("MediaPlayer.Previous", "");
        Ok(())
    }

    async fn resume(&self) -> HandlerResult<()> {
        self.inner.tracer.handler("MediaPlayer.Resume", "");
        self.lock().play_state = "PLAYING".to_owned();
        Ok(())
    }

    async fn set_position(&self, position_msecs: i64) -> HandlerResult<()> {
        self.inner.tracer.handler(
            "MediaPlayer.SetPosition",
            &format!("position={position_msecs}"),
        );
        self.lock().position_ms = position_msecs;
        Ok(())
    }

    async fn stop(&self) -> HandlerResult<()> {
        self.inner.tracer.handler("MediaPlayer.Stop", "");
        let mut state = self.lock();
        state.play_state = "STOPPED".to_owned();
        state.position_ms = 0;
        state.current_index = -1;
        state.next_index = -1;
        Ok(())
    }

    async fn update_playlist(
        &self,
        playlist_items: Vec<MediaItem>,
        index: i32,
        controller_type: String,
        playlist_user_data: String,
    ) -> HandlerResult<()> {
        self.inner.tracer.handler(
            "MediaPlayer.UpdatePlaylist",
            &format!(
                "{} élément(s), index={index}, contrôleur={controller_type:?}, données={playlist_user_data:?}",
                playlist_items.len()
            ),
        );
        let mut state = self.lock();
        state.media_items = playlist_items;
        state.current_index = index;
        state.next_index = if index >= 0 { index + 1 } else { -1 };
        Ok(())
    }

    async fn enabled_controls(&self) -> HandlerResult<HashMap<String, bool>> {
        // Clés relevées sur un lecteur réel ; elles ne sont pas documentées.
        Ok(HashMap::from([
            ("next".to_owned(), true),
            ("previous".to_owned(), true),
            ("seek".to_owned(), true),
            ("loopMode".to_owned(), true),
            ("shuffleMode".to_owned(), true),
        ]))
    }

    async fn interruptible(&self) -> HandlerResult<bool> {
        Ok(self.lock().interruptible)
    }

    async fn loop_mode(&self) -> HandlerResult<String> {
        Ok(self.lock().loop_mode.clone())
    }

    async fn set_loop_mode(&self, mode: String) -> HandlerResult<()> {
        self.inner
            .tracer
            .handler("MediaPlayer.SetLoopMode", &format!("mode={mode:?}"));
        self.lock().loop_mode = mode;
        Ok(())
    }

    async fn play_state(&self) -> HandlerResult<PlayState> {
        let state = self.lock();
        Ok(PlayState {
            state: state.play_state.clone(),
            position_ms: state.position_ms,
            sample_rate: 0,
            audio_channels: 0,
            bits_per_sample: 0,
            current_index: state.current_index,
            next_index: state.next_index,
            media_items: state.media_items.clone(),
        })
    }

    async fn shuffle_mode(&self) -> HandlerResult<String> {
        Ok(self.lock().shuffle_mode.clone())
    }

    async fn set_shuffle_mode(&self, mode: String) -> HandlerResult<()> {
        self.inner
            .tracer
            .handler("MediaPlayer.SetShuffleMode", &format!("mode={mode:?}"));
        self.lock().shuffle_mode = mode;
        Ok(())
    }

    async fn version(&self) -> HandlerResult<u16> {
        // Version observée sur un lecteur réel récent.
        Ok(3)
    }
}

impl ZoneManagerHandler for Device {
    async fn create_zone(
        &self,
        slaves: Vec<String>,
    ) -> HandlerResult<(String, i32, HashMap<String, i32>)> {
        let timestamp = self.now_timestamp();
        let zone_id = short_token(16);
        let slave_timestamps = slaves
            .iter()
            .map(|slave| (slave.clone(), timestamp))
            .collect::<HashMap<_, _>>();
        self.begin_local_zone(zone_id.clone(), timestamp, slave_timestamps.clone());
        self.inner.tracer.handler(
            "ZoneManager.CreateZone",
            &format!("zone={zone_id}, timestamp={timestamp}, esclaves={slaves:?} (meneur local)"),
        );
        let _ = self.inner.events.send(DeviceEvent::ZoneCreated {
            zone_id: zone_id.clone(),
            timestamp,
            slaves: slave_timestamps.clone(),
        });
        Ok((zone_id, timestamp, slave_timestamps))
    }

    async fn set_zone_lead(
        &self,
        zone_id: String,
        time_server_ip: String,
        time_server_port: u16,
    ) -> HandlerResult<i32> {
        let timestamp = self
            .zone_lead_return()
            .unwrap_or_else(|| self.now_timestamp());
        let mode = self.zone_lead_mode();
        let (sender, resolved) = {
            let state = self.lock();
            (state.current_sender.clone(), state.resolved_sender.clone())
        };
        let lead_name = resolved
            .clone()
            .or_else(|| sender.clone())
            .unwrap_or_else(|| "inconnu".to_owned());
        let lead_name = device_id_of_service(&lead_name).unwrap_or(lead_name);

        match mode {
            SetZoneLeadMode::Slave => {
                self.begin_remote_zone(zone_id.clone(), lead_name.clone(), timestamp);
            }
            SetZoneLeadMode::Lead => {
                self.begin_local_zone(zone_id.clone(), timestamp, HashMap::new());
            }
        }

        self.inner.tracer.handler(
            "ZoneManager.SetZoneLead",
            &format!(
                "zone={zone_id}, serveur_de_temps={time_server_ip}:{time_server_port}, mode={mode:?}, appelant={sender:?}, meneur_résolu={resolved:?}, retour={timestamp}"
            ),
        );
        Ok(timestamp)
    }

    async fn enabled(&self) -> HandlerResult<bool> {
        Ok(true)
    }

    async fn version(&self) -> HandlerResult<u16> {
        Ok(1)
    }
}

impl McuHandler for Device {
    async fn advance_loop_mode(&self) -> HandlerResult<()> {
        self.inner.tracer.handler("MCU.AdvanceLoopMode", "");
        Ok(())
    }

    async fn get_current_item_url(&self) -> HandlerResult<String> {
        self.inner.tracer.handler("MCU.GetCurrentItemUrl", "");
        Ok(String::new())
    }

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
        self.inner.tracer.handler(
            "MCU.PlayItem",
            &format!(
                "url={url:?}, titre={title:?}, artiste={artist:?}, vignette={thumbnail_url:?}, durée={duration}, album={album:?}, genre={genre:?}"
            ),
        );
        self.lock().play_state = "PLAYING".to_owned();
        Ok(())
    }

    async fn set_external_source(
        &self,
        name: String,
        interruptible: bool,
        volume_ctrl_enabled: bool,
    ) -> HandlerResult<()> {
        self.inner.tracer.handler(
            "MCU.SetExternalSource",
            &format!(
                "source={name:?}, interruptible={interruptible}, volume_contrôlable={volume_ctrl_enabled}"
            ),
        );
        Ok(())
    }

    async fn toggle_shuffle_mode(&self) -> HandlerResult<()> {
        self.inner.tracer.handler("MCU.ToggleShuffleMode", "");
        Ok(())
    }

    async fn version(&self) -> HandlerResult<u16> {
        // Version observée sur un lecteur réel.
        Ok(2)
    }
}

impl VolumeHandler for Device {
    async fn adjust_volume(&self, delta: i16) -> HandlerResult<()> {
        self.inner
            .tracer
            .handler("Volume.AdjustVolume", &format!("delta={delta}"));
        let mut state = self.lock();
        state.volume = (i32::from(state.volume) + i32::from(delta)).clamp(0, 100) as i16;
        Ok(())
    }

    async fn adjust_volume_percent(&self, change: f64) -> HandlerResult<()> {
        self.inner.tracer.handler(
            "Volume.AdjustVolumePercent",
            &format!("changement={change}"),
        );
        let mut state = self.lock();
        let delta = change.round() as i32;
        state.volume = (i32::from(state.volume) + delta).clamp(0, 100) as i16;
        Ok(())
    }

    async fn enabled(&self) -> HandlerResult<bool> {
        Ok(true)
    }

    async fn mute(&self) -> HandlerResult<bool> {
        Ok(self.lock().mute)
    }

    async fn set_mute(&self, muted: bool) -> HandlerResult<()> {
        self.inner
            .tracer
            .handler("Volume.SetMute", &format!("muet={muted}"));
        self.lock().mute = muted;
        Ok(())
    }

    async fn version(&self) -> HandlerResult<u16> {
        Ok(1)
    }

    async fn volume(&self) -> HandlerResult<i16> {
        Ok(self.lock().volume)
    }

    async fn set_volume(&self, volume: i16) -> HandlerResult<()> {
        self.inner
            .tracer
            .handler("Volume.SetVolume", &format!("volume={volume}"));
        self.lock().volume = volume.clamp(0, 100);
        Ok(())
    }

    async fn volume_range(&self) -> HandlerResult<VolumeRange> {
        Ok(VolumeRange {
            min: 0,
            max: 100,
            increment: 1,
        })
    }
}

impl FirmwareHandler for Device {
    async fn check(&self) -> HandlerResult<(bool, String, String)> {
        Ok((false, "0.0.0-demo".to_owned(), String::new()))
    }

    async fn clear_update_status(&self) -> HandlerResult<()> {
        self.inner.tracer.handler("Firmware.ClearUpdateStatus", "");
        Ok(())
    }

    async fn set_mcu_version(&self, version: String, reboot: i32) -> HandlerResult<()> {
        self.inner.tracer.handler(
            "Firmware.SetMcuVersion",
            &format!("version={version:?}, redémarrage={reboot}"),
        );
        Ok(())
    }

    async fn update(&self) -> HandlerResult<()> {
        self.inner.tracer.handler("Firmware.Update", "");
        Ok(())
    }

    async fn update_from_url(&self, url: String) -> HandlerResult<()> {
        self.inner
            .tracer
            .handler("Firmware.UpdateFromURL", &format!("url={url:?}"));
        Ok(())
    }

    async fn auto_update(&self) -> HandlerResult<bool> {
        Ok(false)
    }

    async fn set_auto_update(&self, enabled: bool) -> HandlerResult<()> {
        self.inner
            .tracer
            .handler("Firmware.SetAutoUpdate", &format!("activé={enabled}"));
        Ok(())
    }

    async fn current_version(&self) -> HandlerResult<String> {
        Ok("0.0.0-demo".to_owned())
    }

    async fn update_status(&self) -> HandlerResult<FirmwareUpdateStatus> {
        Ok(FirmwareUpdateStatus(0, 0.0, false))
    }

    async fn version(&self) -> HandlerResult<u16> {
        Ok(1)
    }
}

impl McuSystemHandler for Device {
    async fn battery_state(&self) -> HandlerResult<BatteryState> {
        Ok(BatteryState {
            on_battery: false,
            charge_level: 100,
            battery_life: i32::MAX,
            time_to_full_charge: 0,
        })
    }

    async fn firmware_version(&self) -> HandlerResult<String> {
        Ok("0.0.0-demo".to_owned())
    }

    async fn is_password_set(&self) -> HandlerResult<bool> {
        Ok(false)
    }

    async fn system_mode(&self) -> HandlerResult<i32> {
        Ok(0)
    }

    async fn version(&self) -> HandlerResult<u16> {
        Ok(1)
    }
}

impl BluetoothControlHandler for Device {
    async fn enabled(&self) -> HandlerResult<bool> {
        Ok(false)
    }

    async fn set_enabled(&self, enabled: bool) -> HandlerResult<()> {
        self.inner
            .tracer
            .handler("Bluetooth.SetEnabled", &format!("activé={enabled}"));
        Ok(())
    }

    async fn pairable(&self) -> HandlerResult<bool> {
        Ok(false)
    }

    async fn set_pairable(&self, pairable: bool) -> HandlerResult<()> {
        self.inner
            .tracer
            .handler("Bluetooth.SetPairable", &format!("appairable={pairable}"));
        Ok(())
    }

    async fn state(&self) -> HandlerResult<BluetoothState> {
        Ok(BluetoothState(0, 0))
    }

    async fn version(&self) -> HandlerResult<u16> {
        Ok(1)
    }
}

/// Extrait l'identifiant de device d'un nom de service média.
///
/// Le nom `net.allplay.MediaPlayer.i<deviceId>.<instance>` désigne un lecteur ;
/// un vrai esclave renvoie `leadPlayer` sous la forme du seul `deviceId`.
/// Renvoie `None` quand le nom n'a pas la forme attendue.
pub(crate) fn device_id_of_service(name: &str) -> Option<String> {
    let rest = name.strip_prefix("net.allplay.MediaPlayer.i")?;
    let device_id = rest.split('.').next().unwrap_or(rest);
    if device_id.is_empty() {
        None
    } else {
        Some(device_id.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_id_is_extracted_from_a_media_service_name() {
        assert_eq!(
            device_id_of_service("net.allplay.MediaPlayer.i0123456789abcdef.rLX4G7Uzl"),
            Some("0123456789abcdef".to_owned())
        );
        assert_eq!(
            device_id_of_service("net.allplay.MediaPlayer.iabc"),
            Some("abc".to_owned())
        );
        assert_eq!(device_id_of_service(":UjSqSW8l.4"), None);
    }
}
