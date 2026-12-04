// SPDX-License-Identifier: BSL-1.0
//! Lecteurs AllPlay et informations renvoyées par `GetPlayerInfo`.

use std::fmt;

use allplay_client_base::alljoyn::{BusAttachment, SignatureType};
use allplay_client_base::types::ZoneInfo;
use allplay_client_base::{McuClient, MediaPlayerClient, VolumeClient, ZoneManagerClient};

/// Préfixe des noms de service bien connus des lecteurs AllPlay.
///
/// Un lecteur est identifié par `net.allplay.MediaPlayer.i<deviceId>`. Les
/// devices Qualcomm complètent souvent ce nom par un suffixe d'instance
/// (par exemple `net.allplay.MediaPlayer.i<deviceId>.rLX4G7Uzl`). Ce suffixe
/// n'est pas stable : il peut être régénéré au redémarrage du device. Seul le
/// `deviceId` identifie durablement un lecteur. C'est le nom complet que
/// `GetPlayerInfo` place dans le champ `leadPlayer` d'une zone, et celui
/// qu'attend `ZoneManager.CreateZone` pour la liste des esclaves.
pub const PLAYER_NAME_PREFIX: &str = "net.allplay.MediaPlayer.i";

/// Identité stable d'un lecteur : son identifiant de device.
///
/// Le nom de service bien connu complet (`net.allplay.MediaPlayer.i<deviceId>`
/// et son éventuel suffixe d'instance) sert à joindre le lecteur, mais il n'est
/// pas stable : le suffixe d'instance et le `zoneId` peuvent changer au
/// redémarrage. `PlayerId` ne conserve donc que la partie stable, le
/// `deviceId`. Le nom complet reste disponible dans [`Player::service_name`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerId(String);

impl PlayerId {
    /// Crée une identité à partir d'un nom de service bien connu.
    ///
    /// Extrait le `deviceId` des noms `net.allplay.MediaPlayer.i…`. Un nom qui
    /// ne suit pas ce format est conservé tel quel.
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        Self(device_id_of(&name).to_owned())
    }

    /// Renvoie l'identifiant stable du device.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Renvoie l'identifiant stable du device.
    ///
    /// Alias de [`Self::as_str`] qui rappelle la partie du nom dont il s'agit.
    pub fn device_id(&self) -> &str {
        &self.0
    }
}

/// Extrait la partie stable d'un nom de service AllPlay.
///
/// `net.allplay.MediaPlayer.i<deviceId>.rLX4G7Uzl` donne `<deviceId>`. Un nom
/// sans préfixe AllPlay est renvoyé tel quel.
fn device_id_of(name: &str) -> &str {
    let Some(rest) = name.strip_prefix(PLAYER_NAME_PREFIX) else {
        return name;
    };
    rest.rsplit_once('.').map(|(id, _)| id).unwrap_or(rest)
}

impl fmt::Display for PlayerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for PlayerId {
    fn from(name: &str) -> Self {
        Self::new(name)
    }
}

impl From<String> for PlayerId {
    fn from(name: String) -> Self {
        Self::new(name)
    }
}

impl AsRef<str> for PlayerId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// Informations générales d'un lecteur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerInfo {
    /// Nom d'affichage choisi par l'utilisateur.
    pub display_name: String,
    /// Capacités annoncées par le device.
    pub capabilities: Vec<String>,
    /// Volume maximal accepté par le device.
    pub maximum_volume: i32,
}

/// Appartenance d'un lecteur à une zone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerZone {
    /// Identifiant de zone rapporté par le device.
    pub zone_id: String,
    /// Horodatage de la zone.
    pub timestamp: i32,
    /// Identité stable (le `deviceId`) du lecteur maître de la zone.
    ///
    /// `None` signifie que le lecteur est lui-même le maître. Le protocole
    /// transporte cette information dans un variant `(siv)` : une chaîne
    /// désigne le nom AllJoyn du maître, toute autre signature indique que le
    /// lecteur est maître. Cette sémantique est reconstituée depuis
    /// l'implémentation tierce
    /// [`Tchaikovsky`](https://github.com/dominicdesu/tchaikovsky) ; elle n'est
    /// pas documentée publiquement par Qualcomm.
    pub lead: Option<PlayerId>,
}

impl PlayerZone {
    /// Convertit la structure `ZoneInfo` (`(siv)`) renvoyée par `GetPlayerInfo`.
    ///
    /// # Erreurs
    ///
    /// Renvoie une erreur si le variant `leadPlayer` est une chaîne mais que
    /// son contenu ne peut pas être décodé en `String`.
    pub fn from_zone_info(zone: &ZoneInfo) -> Result<Self, String> {
        let lead = if matches!(zone.lead_player.signature_type(), SignatureType::String) {
            Some(PlayerId::new(
                zone.lead_player.clone().into_inner::<String>()?,
            ))
        } else {
            None
        };

        Ok(Self {
            zone_id: zone.zone_id.clone(),
            timestamp: zone.timestamp,
            lead,
        })
    }
}

/// Un lecteur AllPlay découvert sur le bus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    /// Identité stable du lecteur (son `deviceId`).
    pub id: PlayerId,
    /// Nom de service bien connu complet du endpoint média.
    ///
    /// C'est le nom que `GetPlayerInfo` transmet dans le champ `leadPlayer`
    /// d'une zone et celui qu'attend `ZoneManager.CreateZone` pour les
    /// esclaves. Son suffixe d'instance pouvant changer, il ne doit pas servir
    /// d'identité mais seulement d'adresse.
    pub service_name: String,
    /// Nom AllJoyn utilisé comme destination pour ce lecteur.
    ///
    /// Il s'agit du nom unique relayé quand le routeur permet de le relier au
    /// nom bien connu, sinon du nom bien connu annoncé (par exemple avec le
    /// routeur AllJoyn de référence).
    pub unique_name: String,
    /// Port de session annoncé par le lecteur.
    pub session_port: u16,
    /// Identifiant de la session AllJoyn ouverte vers ce lecteur.
    pub session_id: u32,
    /// Informations `GetPlayerInfo`.
    pub info: PlayerInfo,
    /// Zone rapportée par le lecteur.
    pub zone: PlayerZone,
}

impl Player {
    /// Indique si ce lecteur est le maître de sa zone.
    pub fn is_lead(&self) -> bool {
        self.zone.lead.is_none()
    }

    /// Renvoie le maître de la zone, ou `None` si ce lecteur est lui-même maître.
    pub fn lead(&self) -> Option<&PlayerId> {
        self.zone.lead.as_ref()
    }

    /// Construit un client `net.allplay.MediaPlayer` pour ce lecteur.
    pub fn media_player<'a>(&self, bus: &'a BusAttachment) -> MediaPlayerClient<'a> {
        MediaPlayerClient::for_service(bus, self.unique_name.clone())
            .with_session_id(self.session_id)
    }

    /// Construit un client `net.allplay.ZoneManager` pour ce lecteur.
    pub fn zone_manager<'a>(&self, bus: &'a BusAttachment) -> ZoneManagerClient<'a> {
        ZoneManagerClient::for_service(bus, self.unique_name.clone())
            .with_session_id(self.session_id)
    }

    /// Construit un client `org.alljoyn.Control.Volume` pour ce lecteur.
    pub fn volume<'a>(&self, bus: &'a BusAttachment) -> VolumeClient<'a> {
        VolumeClient::for_service(bus, self.unique_name.clone()).with_session_id(self.session_id)
    }

    /// Construit un client `net.allplay.MCU` pour ce lecteur.
    pub fn mcu<'a>(&self, bus: &'a BusAttachment) -> McuClient<'a> {
        McuClient::for_service(bus, self.unique_name.clone()).with_session_id(self.session_id)
    }
}

#[cfg(test)]
mod tests {
    use allplay_client_base::alljoyn::AllJoynVariant;

    use super::*;

    fn zone_info(lead: AllJoynVariant) -> ZoneInfo {
        ZoneInfo {
            zone_id: "zone-1".to_owned(),
            timestamp: 42,
            lead_player: lead,
        }
    }

    #[test]
    fn a_string_lead_marks_the_player_as_a_slave() {
        let info =
            zone_info(AllJoynVariant::new("net.allplay.MediaPlayer.iabcd".to_owned()).unwrap());
        let zone = PlayerZone::from_zone_info(&info).unwrap();

        assert_eq!(
            zone.lead,
            Some(PlayerId::new("net.allplay.MediaPlayer.iabcd"))
        );
    }

    #[test]
    fn a_non_string_lead_marks_the_player_as_the_lead() {
        let info = zone_info(AllJoynVariant::new(0u32).unwrap());
        let zone = PlayerZone::from_zone_info(&info).unwrap();

        assert_eq!(zone.lead, None);
    }

    #[test]
    fn player_id_exposes_the_device_id() {
        let id = PlayerId::new("net.allplay.MediaPlayer.iabcd");

        assert_eq!(id.as_str(), "abcd");
        assert_eq!(id.device_id(), "abcd");
    }

    #[test]
    fn player_id_hides_the_instance_suffix() {
        let id = PlayerId::new("net.allplay.MediaPlayer.iabcd.rLX4G7Uzl");

        assert_eq!(id.as_str(), "abcd");
    }

    #[test]
    fn instance_suffixes_share_the_same_identity() {
        let first = PlayerId::new("net.allplay.MediaPlayer.iabcd.rLX4G7Uzl");
        let second = PlayerId::new("net.allplay.MediaPlayer.iabcd.rjstWzR9N");

        assert_eq!(first, second);
    }

    #[test]
    fn player_id_keeps_unknown_names_intact() {
        let id = PlayerId::new("org.example.Player");

        assert_eq!(id.device_id(), "org.example.Player");
    }
}
