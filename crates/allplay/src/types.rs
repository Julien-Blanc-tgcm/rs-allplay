// SPDX-License-Identifier: BSL-1.0
//! Types AllJoyn utilisés par les interfaces AllPlay.
//!
//! Les signatures de ces types suivent les XML de référence du dossier
//! `introspection/`. Les structures dont les champs ne sont pas nommés dans
//! l'introspection sont représentées par des tuples, dans l'ordre de la
//! signature AllJoyn.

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

/// Informations réseau, signature `(iayayayaysy)`.
///
/// La sémantique des champs n'est pas documentée publiquement ; ils sont
/// conservés dans l'ordre de la signature d'introspection.
#[derive(Debug, Clone, PartialEq, AllJoynValue)]
pub struct NetworkInfo(
    /// Champ entier.
    pub i32,
    /// Premier tableau d'octets.
    pub Vec<u8>,
    /// Deuxième tableau d'octets.
    pub Vec<u8>,
    /// Troisième tableau d'octets.
    pub Vec<u8>,
    /// Quatrième tableau d'octets.
    pub Vec<u8>,
    /// Chaîne.
    pub String,
    /// Champ octet.
    pub u8,
);

/// Entrée réseau détaillée, signature `(iyayaysyi)`.
///
/// La sémantique des champs n'est pas documentée publiquement ; ils sont
/// conservés dans l'ordre de la signature d'introspection.
#[derive(Debug, Clone, PartialEq, AllJoynValue)]
pub struct NetworkInfoEntry(
    /// Champ entier.
    pub i32,
    /// Premier champ octet.
    pub u8,
    /// Premier tableau d'octets.
    pub Vec<u8>,
    /// Deuxième tableau d'octets.
    pub Vec<u8>,
    /// Chaîne.
    pub String,
    /// Second champ octet.
    pub u8,
    /// Second champ entier.
    pub i32,
);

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
}
