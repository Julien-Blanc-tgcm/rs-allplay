// SPDX-License-Identifier: BSL-1.0
//! Types AllJoyn utilisés par les interfaces AllPlay.
//!
//! Les signatures de ces types suivent les XML de référence du dossier
//! `introspection/`. Les structures dont les champs ne sont pas décrits par
//! l'introspection sont nommés d'après les valeurs observées sur un device
//! réel ; les points encore incertains sont signalés dans leur documentation.

use std::collections::HashMap;

use alljoyn::{AllJoynValue, AllJoynVariant};

/// Un élément de la playlist, signature `(ssssxsssa{ss}a{sv}v)`.
#[derive(Debug, Clone, PartialEq, AllJoynValue)]
pub struct MediaItem {
    /// URL du média.
    pub url: String,
    /// Titre.
    pub title: String,
    /// Artiste.
    pub artist: String,
    /// URL de la vignette.
    pub thumbnail_url: String,
    /// Durée en millisecondes.
    pub duration_ms: i64,
    /// Type de média (par exemple `mp3`).
    pub media_type: String,
    /// Album.
    pub album: String,
    /// Genre.
    pub genre: String,
    /// Métadonnées complémentaires texte.
    pub other_data: HashMap<String, String>,
    /// Métadonnées complémentaires typées.
    pub medium_desc: HashMap<String, AllJoynVariant>,
    /// Données applicatives opaques.
    pub user_data: AllJoynVariant,
}

/// Informations de zone, signature `(siv)`.
#[derive(Debug, Clone, PartialEq, AllJoynValue)]
pub struct ZoneInfo {
    /// Identifiant de la zone.
    pub zone_id: String,
    /// Horodatage de la zone.
    pub timestamp: i32,
    /// Meneur de la zone (`net.allplay.MediaPlayer.i<device>` le plus souvent).
    pub lead_player: AllJoynVariant,
}

/// État de lecture, signature `(sxuuuiia(ssssxsssa{ss}a{sv}v))`.
#[derive(Debug, Clone, PartialEq, AllJoynValue)]
pub struct PlayState {
    /// État (`PLAYING`, `PAUSED`, `STOPPED`, ...).
    pub state: String,
    /// Position en millisecondes.
    pub position_ms: i64,
    /// Fréquence d'échantillonnage.
    pub sample_rate: u32,
    /// Nombre de canaux audio.
    pub audio_channels: u32,
    /// Nombre de bits par échantillon.
    pub bits_per_sample: u32,
    /// Index de l'élément courant.
    pub current_index: i32,
    /// Index de l'élément suivant.
    pub next_index: i32,
    /// Éléments de la playlist courante.
    pub media_items: Vec<MediaItem>,
}

/// Plage de volume, signature `(nnn)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, AllJoynValue)]
pub struct VolumeRange {
    /// Volume minimal.
    pub min: i16,
    /// Volume maximal.
    pub max: i16,
    /// Pas d'incrément.
    pub increment: i16,
}

/// État de la batterie, signature `(byii)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, AllJoynValue)]
pub struct BatteryState {
    /// `true` si l'appareil fonctionne sur batterie.
    pub on_battery: bool,
    /// Niveau de charge en pourcentage.
    pub charge_level: u8,
    /// Autonomie restante.
    pub battery_life: i32,
    /// Temps restant avant charge complète.
    pub time_to_full_charge: i32,
}

/// État de mise à jour du firmware, signature `(idb)`.
///
/// La sémantique des champs n'est pas documentée publiquement ; ils sont
/// conservés dans l'ordre de la signature d'introspection.
#[derive(Debug, Clone, Copy, PartialEq, AllJoynValue)]
pub struct FirmwareUpdateStatus(
    /// Premier champ entier.
    pub i32,
    /// Champ flottant.
    pub f64,
    /// Champ booléen.
    pub bool,
);

/// Informations réseau de l'interface active, signature `(iayayayaysy)`.
///
/// Les valeurs relevées sur un device observé décrivent deux interfaces :
/// l'interface Wi-Fi associée (`ipv4`, `mac`, `ssid`) et une seconde interface
/// sans SSID (`secondary_ipv4`, `secondary_mac`), dont l'adresse IPv4 est
/// lien-local (`169.254.0.0/16`).
#[derive(Debug, Clone, PartialEq, AllJoynValue)]
pub struct NetworkInfo {
    /// Type ou état de l'interface active (1 sur le device observé).
    pub mode: i32,
    /// Adresse IPv4 de l'interface active (4 octets).
    pub ipv4: Vec<u8>,
    /// Adresse MAC de l'interface active (6 octets).
    pub mac: Vec<u8>,
    /// Adresse IPv4 de la seconde interface (4 octets).
    pub secondary_ipv4: Vec<u8>,
    /// Adresse MAC de la seconde interface (6 octets).
    pub secondary_mac: Vec<u8>,
    /// SSID de l'interface Wi-Fi associée, vide sinon.
    pub ssid: String,
    /// Force du signal de l'interface active, sur un octet.
    ///
    /// La valeur observée fluctue entre 216 et 222. L'échelle n'est pas
    /// documentée : il peut s'agir d'un RSSI signé (217 = -39 dBm) ou d'une
    /// qualité sur 0–255.
    pub signal_strength: u8,
}

/// Une interface réseau, signature `(iyayaysyi)`.
///
/// Deux entrées ont été observées : l'interface Wi-Fi associée (index 1) et
/// une seconde interface inactive (index 2, adresse lien-local, sans SSID).
#[derive(Debug, Clone, PartialEq, AllJoynValue)]
pub struct NetworkInfoEntry {
    /// Index de l'interface (1 et 2 sur le device observé).
    pub index: i32,
    /// Type ou état de l'interface : 1 pour l'interface Wi-Fi associée, 0 pour
    /// la seconde interface sur le device observé.
    pub mode: u8,
    /// Adresse IPv4 (4 octets).
    pub ipv4: Vec<u8>,
    /// Adresse MAC (6 octets).
    pub mac: Vec<u8>,
    /// SSID de l'interface Wi-Fi associée, vide sinon.
    pub ssid: String,
    /// Force du signal, sur un octet (voir [`NetworkInfo::signal_strength`]).
    pub signal_strength: u8,
    /// Fréquence en MHz de l'interface associée.
    ///
    /// La valeur observée est 2432, soit le centre du canal 5 en 2,4 GHz ;
    /// elle vaut 0 pour la seconde interface. L'unité reste à confirmer.
    pub frequency_mhz: i32,
}

/// État Bluetooth, signature `(uu)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, AllJoynValue)]
pub struct BluetoothState(
    /// Première valeur d'état.
    pub u32,
    /// Seconde valeur d'état.
    pub u32,
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures_match_introspection() {
        assert_eq!(MediaItem::signature(), "(ssssxsssa{ss}a{sv}v)");
        assert_eq!(ZoneInfo::signature(), "(siv)");
        assert_eq!(PlayState::signature(), "(sxuuuiia(ssssxsssa{ss}a{sv}v))");
        assert_eq!(VolumeRange::signature(), "(nnn)");
        assert_eq!(BatteryState::signature(), "(byii)");
        assert_eq!(FirmwareUpdateStatus::signature(), "(idb)");
        assert_eq!(NetworkInfo::signature(), "(iayayayaysy)");
        assert_eq!(NetworkInfoEntry::signature(), "(iyayaysyi)");
        assert_eq!(BluetoothState::signature(), "(uu)");
    }

    #[test]
    fn zone_info_round_trip() {
        let zone = ZoneInfo {
            zone_id: "zone".to_owned(),
            timestamp: 42,
            lead_player: AllJoynVariant::new("lead".to_owned()).unwrap(),
        };
        let value = zone.clone().into_value().unwrap();
        assert_eq!(ZoneInfo::from_value(value).unwrap(), zone);
    }

    #[test]
    fn battery_state_round_trip() {
        let state = BatteryState {
            on_battery: true,
            charge_level: 87,
            battery_life: 3600,
            time_to_full_charge: -1,
        };
        let value = state.into_value().unwrap();
        assert_eq!(BatteryState::from_value(value).unwrap(), state);
    }

    #[test]
    fn network_info_round_trip() {
        let info = NetworkInfo {
            mode: 1,
            ipv4: vec![192, 0, 2, 10],
            mac: vec![0x02, 0x00, 0x00, 0x00, 0x00, 0x01],
            secondary_ipv4: vec![169, 254, 10, 20],
            secondary_mac: vec![0x02, 0x00, 0x00, 0x00, 0x00, 0x02],
            ssid: "example-network".to_owned(),
            signal_strength: 200,
        };
        let value = info.clone().into_value().unwrap();
        assert_eq!(NetworkInfo::from_value(value).unwrap(), info);
    }

    #[test]
    fn network_info_entry_round_trip() {
        let entry = NetworkInfoEntry {
            index: 1,
            mode: 1,
            ipv4: vec![192, 0, 2, 10],
            mac: vec![0x02, 0x00, 0x00, 0x00, 0x00, 0x01],
            ssid: "example-network".to_owned(),
            signal_strength: 200,
            frequency_mhz: 2412,
        };
        let value = entry.clone().into_value().unwrap();
        assert_eq!(NetworkInfoEntry::from_value(value).unwrap(), entry);
    }
}
