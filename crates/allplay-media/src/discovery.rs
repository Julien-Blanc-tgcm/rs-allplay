// SPDX-License-Identifier: BSL-1.0
//! Découverte AllJoyn et construction incrémentale des zones.

use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use allplay_client_base::alljoyn::{
    AboutAnnouncement, BusAttachment, BusError, DiscoveryEvent, FindAdvertisedNameReply, Value,
};
use allplay_client_base::constants::{
    MEDIA_PLAYER_INTERFACE, MEDIA_PLAYER_PATH, MEDIA_PLAYER_PORT, MEDIA_PLAYER_SERVICE,
};
use allplay_client_base::{MediaPlayerClient, ZoneInfo};

use crate::{Player, PlayerId, PlayerInfo, PlayerZone, Zones};

const DBUS_SERVICE: &str = "org.freedesktop.DBus";
const DBUS_PATH: &str = "/org/freedesktop/DBus";
const DBUS_INTERFACE: &str = "org.freedesktop.DBus";

/// Délai maximal accordé à une interrogation de noms.
///
/// Un routeur de référence ne répond pas aux appels adressés au démon d'un
/// routeur distant : sans borne, la résolution resterait bloquée et les
/// événements de découverte ne seraient jamais traités.
const NAME_QUERY_TIMEOUT: Duration = Duration::from_secs(2);

/// Erreur remontée pendant la découverte ou l'interrogation d'un lecteur.
#[derive(Debug)]
pub enum DiscoveryError {
    /// Erreur de transport, de session ou d'appel AllJoyn.
    Bus(BusError),
    /// La structure `ZoneInfo` d'un lecteur est inexploitable.
    InvalidZoneInfo(String),
    /// Le routeur a refusé de démarrer la découverte.
    DiscoveryRefused(FindAdvertisedNameReply),
}

impl fmt::Display for DiscoveryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bus(error) => write!(f, "erreur AllJoyn : {error}"),
            Self::InvalidZoneInfo(error) => {
                write!(f, "informations de zone inexploitables : {error}")
            }
            Self::DiscoveryRefused(reply) => {
                write!(f, "le routeur a refusé la découverte : {reply:?}")
            }
        }
    }
}

impl std::error::Error for DiscoveryError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Bus(error) => Some(error),
            Self::InvalidZoneInfo(_) | Self::DiscoveryRefused(_) => None,
        }
    }
}

impl From<BusError> for DiscoveryError {
    fn from(error: BusError) -> Self {
        Self::Bus(error)
    }
}

/// Découverte des lecteurs AllPlay et des zones qu'ils composent.
///
/// Le répertoire [`Zones`] est mis à jour au fil des événements :
///
/// 1. une annonce `About` est reconnue par la présence de l'objet média
///    `/net/allplay/MediaPlayer` ;
/// 2. le nom de service bien connu du lecteur est retrouvé à partir de son nom
///    unique : le routeur qui a relayé l'annonce expose ses noms avec
///    `ListNames` et `GetNameOwner` permet de sélectionner celui qui appartient
///    à l'émetteur ;
/// 3. une session est ouverte et `GetPlayerInfo` fournit la zone du lecteur ;
/// 4. le lecteur est inséré dans [`Zones`], ce qui crée sa zone s'il en est le
///    maître ou le rattache à une zone existante s'il est esclave.
///
/// `FindAdvertisedName` reste utilisé lorsqu'un routeur annonce réellement ses
/// noms. C'est notamment le cas du routeur AllJoyn de référence : il fournit le
/// nom bien connu directement, sans que `GetNameOwner` ne connaisse son
/// propriétaire, et le lecteur est alors construit depuis ce nom. Les devices
/// AllPlay de Qualcomm interrogés à travers un routeur qui ne rediffuse pas ces
/// noms se signalent uniquement par leurs annonces `About`, d'où la résolution
/// par `ListNames`. Une annonce dont le nom n'a pas encore pu être résolu est
/// conservée en attente jusqu'à la prochaine annonce du même lecteur.
///
/// Ce nom bien connu sert à joindre le lecteur, mais seul son `deviceId` est
/// stable : le suffixe d'instance et le `zoneId` peuvent changer au
/// redémarrage. [`PlayerId`] ne conserve donc que le `deviceId`, tandis que le
/// nom complet reste disponible dans [`Player::service_name`].
///
/// Les appels de résolution sont bornés à deux secondes : le routeur de
/// référence ne répond pas aux appels adressés au démon d'un routeur distant,
/// et une attente infinie empêcherait de traiter les noms annoncés.
///
/// # Exemple
///
/// ```no_run
/// use allplay_media::alljoyn::BusAttachment;
/// use allplay_media::Discovery;
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let bus = BusAttachment::new();
/// bus.connect_tcp("127.0.0.1:9955").await?;
///
/// let mut discovery = Discovery::new(&bus);
/// discovery
///     .run(|zones| {
///         for zone in zones.zones() {
///             println!(
///                 "zone {} : {} ({} esclave(s))",
///                 zone.zone_id(),
///                 zone.lead().id.device_id(),
///                 zone.slaves().len()
///             );
///         }
///     })
///     .await?;
/// # Ok(())
/// # }
/// ```
pub struct Discovery<'a> {
    bus: &'a BusAttachment,
    zones: Zones,
    names: BTreeMap<String, String>,
    pending: Vec<AboutAnnouncement>,
    /// Le routeur annonce les noms sans exposer leur propriétaire.
    ///
    /// C'est le comportement du routeur AllJoyn de référence : les lecteurs
    /// sont alors construits directement depuis leur nom bien connu, sans
    /// attendre la résolution inverse par `ListNames`.
    advertised_names: bool,
}

impl<'a> Discovery<'a> {
    /// Crée une découverte vide sur `bus`.
    pub fn new(bus: &'a BusAttachment) -> Self {
        Self {
            bus,
            zones: Zones::new(),
            names: BTreeMap::new(),
            pending: Vec::new(),
            advertised_names: false,
        }
    }

    /// Renvoie le répertoire de zones courant.
    pub fn zones(&self) -> &Zones {
        &self.zones
    }

    /// Consomme la découverte et renvoie son répertoire de zones.
    pub fn into_zones(self) -> Zones {
        self.zones
    }

    /// Enregistre une annonce AllJoyn.
    ///
    /// Les annonces qui ne concernent pas l'objet média AllPlay sont ignorées.
    /// Si le nom de service du lecteur n'est pas encore connu, il est résolu
    /// auprès du routeur émetteur. Renvoie `true` si le répertoire de zones a
    /// changé.
    pub async fn ingest_announcement(
        &mut self,
        announcement: AboutAnnouncement,
    ) -> Result<bool, DiscoveryError> {
        if !has_media_object(&announcement) {
            return Ok(false);
        }

        if self
            .well_known_name_for_owner(&announcement.sender)
            .is_some()
        {
            return self.process_announcement(announcement).await;
        }

        // Quand le routeur annonce les noms, chaque lecteur a déjà été
        // construit depuis son nom bien connu : inutile de tenter une
        // résolution inverse que le routeur de référence ne sait pas servir.
        if self.advertised_names {
            return Ok(false);
        }

        match self.resolve_well_known_name(&announcement.sender).await? {
            Some(name) => {
                self.names.insert(name, announcement.sender.clone());
                // Cette annonce est la plus récente : les copies en attente
                // du même lecteur sont devenues inutiles.
                self.pending
                    .retain(|pending| pending.sender != announcement.sender);
            }
            None => {
                self.pending.push(announcement);
                return Ok(false);
            }
        }

        self.process_announcement(announcement).await
    }

    /// Enregistre un nom de service annoncé.
    ///
    /// Avec un routeur qui possède encore l'association nom/propriétaire, le
    /// nom est relié à son propriétaire unique et les annonces en attente sont
    /// traitées. Avec un routeur qui expose seulement le nom bien connu, comme
    /// le routeur AllJoyn de référence, le lecteur est construit directement
    /// depuis ce nom. Renvoie `true` si le répertoire de zones a changé.
    pub async fn ingest_advertised_name(&mut self, name: &str) -> Result<bool, DiscoveryError> {
        if !is_media_service_name(name) {
            return Ok(false);
        }

        let id = PlayerId::new(name);
        let owner = self.name_owner(name).await?;
        let mut changed = false;

        if let Some(owner) = &owner {
            if self.names.get(name) != Some(owner) {
                self.names.insert(name.to_owned(), owner.clone());
                changed = self.flush_pending().await?;
            }
        }

        // Le nom annoncé suffit à joindre la session quand le routeur ne sait
        // pas à quel propriétaire il appartient (routeur de référence). Les
        // annonces About ne sont alors plus la source des informations du
        // lecteur. Tant que le routeur expose ses propriétaires, les annonces
        // restent utilisées et le nom ne sert qu'à établir la correspondance.
        if owner.is_none() {
            changed |= self
                .refresh_player(id, name.to_owned(), name.to_owned(), MEDIA_PLAYER_PORT)
                .await?;
            self.advertised_names = true;
        }

        Ok(changed)
    }

    /// Oublie un nom de service annoncé.
    ///
    /// Si c'était le dernier nom connu de son propriétaire, le lecteur associé
    /// est retiré des zones et sa session est fermée. Un lecteur construit
    /// directement depuis son nom bien connu est retiré de la même façon.
    /// Renvoie `true` si le répertoire de zones a changé.
    pub async fn forget_advertised_name(&mut self, name: &str) -> Result<bool, DiscoveryError> {
        let Some(owner) = self.names.remove(name) else {
            let id = PlayerId::new(name);
            let Some(player) = self.zones.player(&id) else {
                return Ok(false);
            };
            // Un nom perdu peut être une ancienne instance déjà remplacée par
            // un nouveau suffixe du même device : ne pas retirer le lecteur.
            if player.service_name != name && player.unique_name != name {
                return Ok(false);
            }
            let Some(player) = self.zones.remove(&id) else {
                return Ok(false);
            };
            let _ = self.bus.leave_session(player.session_id).await;
            if self.zones.players().next().is_none() {
                self.advertised_names = false;
            }
            return Ok(true);
        };

        self.pending
            .retain(|announcement| announcement.sender != owner);

        // Un même propriétaire peut annoncer plusieurs noms (par exemple un
        // alias `.quiet`). Tant qu'un autre nom subsiste, le lecteur reste.
        if self.names.values().any(|known| known == &owner) {
            return Ok(false);
        }

        let Some(id) = self
            .zones
            .players()
            .find(|player| player.unique_name == owner)
            .map(|player| player.id.clone())
        else {
            return Ok(false);
        };

        let Some(player) = self.zones.remove(&id) else {
            return Ok(false);
        };
        let _ = self.bus.leave_session(player.session_id).await;
        if self.zones.players().next().is_none() {
            self.advertised_names = false;
        }
        Ok(true)
    }

    /// Lance la découverte jusqu'à annulation de la future.
    ///
    /// La fonction s'abonne aux annonces `About`, démarre `WhoImplements` et
    /// `FindAdvertisedName` sur `net.allplay.MediaPlayer`, puis met à jour
    /// `on_change` après chaque modification des zones. L'annulation se fait en
    /// abandonnant la future (par exemple avec `tokio::select!`) ; les
    /// abonnements AllJoyn sont alors arrêtés avec la connexion ou par un appel
    /// explicite à `cancel_*`.
    pub async fn run<F>(&mut self, mut on_change: F) -> Result<(), DiscoveryError>
    where
        F: FnMut(&Zones),
    {
        let mut announcements = self.bus.subscribe_about_announcements();
        self.bus.who_implements().await?;

        let (reply, mut discovery) = self.bus.find_advertised_name(MEDIA_PLAYER_SERVICE).await?;
        if !matches!(
            reply,
            FindAdvertisedNameReply::Success | FindAdvertisedNameReply::AlreadyDiscovering
        ) {
            let _ = self.bus.cancel_who_implements().await;
            return Err(DiscoveryError::DiscoveryRefused(reply));
        }

        let result: Result<(), DiscoveryError> = async {
            loop {
                tokio::select! {
                    // Les noms annoncés sont prioritaires : avec le routeur de
                    // référence, ils évitent une résolution inverse coûteuse.
                    biased;
                    event = discovery.recv() => {
                        match event? {
                            DiscoveryEvent::FoundAdvertisedName { name, .. } => {
                                if self.ingest_advertised_name(&name).await? {
                                    on_change(&self.zones);
                                }
                            }
                            DiscoveryEvent::LostAdvertisedName { name, .. } => {
                                if self.forget_advertised_name(&name).await? {
                                    on_change(&self.zones);
                                }
                            }
                        }
                    }
                    announcement = announcements.recv() => {
                        if self.ingest_announcement(announcement?).await? {
                            on_change(&self.zones);
                        }
                    }
                }
            }
        }
        .await;

        let _ = self
            .bus
            .cancel_find_advertised_name(MEDIA_PLAYER_SERVICE)
            .await;
        let _ = self.bus.cancel_who_implements().await;
        result
    }

    /// Traite une annonce dont le propriétaire est déjà connu.
    async fn process_announcement(
        &mut self,
        announcement: AboutAnnouncement,
    ) -> Result<bool, DiscoveryError> {
        let Some(service_name) = self.well_known_name_for_owner(&announcement.sender) else {
            return Ok(false);
        };
        let id = PlayerId::new(&service_name);
        self.refresh_player(
            id,
            service_name,
            announcement.sender,
            announcement.session_port,
        )
        .await
    }

    /// Ouvre ou actualise la session d'un lecteur identifié par son nom.
    ///
    /// `service_name` est le nom bien connu complet du lecteur ; `destination`
    /// est le nom AllJoyn utilisé pour joindre la session (nom unique relayé
    /// quand il est connu, sinon nom bien connu annoncé).
    async fn refresh_player(
        &mut self,
        id: PlayerId,
        service_name: String,
        destination: String,
        session_port: u16,
    ) -> Result<bool, DiscoveryError> {
        let existing = self.zones.player(&id).cloned();

        let same_session = existing.as_ref().is_some_and(|player| {
            player.unique_name == destination && player.session_port == session_port
        });

        if !same_session {
            if let Some(player) = &existing {
                let _ = self.bus.leave_session(player.session_id).await;
            }
        }

        let (session_id, (display_name, capabilities, maximum_volume, zone_info)) = if same_session
        {
            let session_id = existing
                .as_ref()
                .expect("same_session implique un lecteur existant")
                .session_id;
            match get_player_info(self.bus, &destination, session_id).await {
                Ok(info) => (session_id, info),
                Err(_) => {
                    // La session a peut-être expiré : on la remplace.
                    let _ = self.bus.leave_session(session_id).await;
                    self.join_and_fetch_info(&destination, session_port).await?
                }
            }
        } else {
            self.join_and_fetch_info(&destination, session_port).await?
        };

        let zone = match PlayerZone::from_zone_info(&zone_info) {
            Ok(zone) => zone,
            Err(error) => {
                if !same_session {
                    let _ = self.bus.leave_session(session_id).await;
                }
                return Err(DiscoveryError::InvalidZoneInfo(error));
            }
        };

        let player = Player {
            id,
            service_name,
            unique_name: destination,
            session_port,
            session_id,
            info: PlayerInfo {
                display_name,
                capabilities,
                maximum_volume,
            },
            zone,
        };

        let changed = existing.as_ref() != Some(&player);
        self.zones.insert(player);
        Ok(changed)
    }

    /// Ouvre une session puis interroge `GetPlayerInfo`.
    ///
    /// La session est refermée si l'appel échoue, pour ne pas laisser de
    /// session inutilisée ouverte.
    async fn join_and_fetch_info(
        &self,
        destination: &str,
        session_port: u16,
    ) -> Result<(u32, (String, Vec<String>, i32, ZoneInfo)), DiscoveryError> {
        let session_id = self.bus.join_session(destination, session_port).await?;
        match get_player_info(self.bus, destination, session_id).await {
            Ok(info) => Ok((session_id, info)),
            Err(error) => {
                let _ = self.bus.leave_session(session_id).await;
                Err(error.into())
            }
        }
    }

    /// Traite les annonces en attente dont le propriétaire est désormais connu.
    async fn flush_pending(&mut self) -> Result<bool, DiscoveryError> {
        let pending = std::mem::take(&mut self.pending);
        let mut changed = false;

        for announcement in pending {
            if self
                .well_known_name_for_owner(&announcement.sender)
                .is_none()
            {
                self.pending.push(announcement);
            } else if self.process_announcement(announcement).await? {
                changed = true;
            }
        }

        Ok(changed)
    }

    /// Renvoie le nom de service bien connu complet associé à un nom unique.
    fn well_known_name_for_owner(&self, owner: &str) -> Option<String> {
        self.names
            .iter()
            .find(|(_, known_owner)| known_owner.as_str() == owner)
            .map(|(name, _)| name.clone())
    }

    /// Retrouve le nom de service bien connu qui appartient à `owner`.
    ///
    /// Le nom unique d'un device relayé (`:GUID.n`) porte le GUID de son
    /// routeur ; le démon de ce routeur répond sur `:GUID.1`. On l'interroge
    /// avec `ListNames`, puis on sélectionne le nom média dont `GetNameOwner`
    /// renvoie exactement `owner`. Le routeur local est essayé en premier pour
    /// les lecteurs connectés directement.
    async fn resolve_well_known_name(&self, owner: &str) -> Result<Option<String>, BusError> {
        let mut destinations = vec![DBUS_SERVICE.to_owned()];
        if let Some(daemon) = relay_daemon_name(owner) {
            if daemon != DBUS_SERVICE {
                destinations.push(daemon);
            }
        }

        for destination in destinations {
            let names = match self.list_names(&destination).await {
                Ok(names) => names,
                Err(BusError::RemoteError(_) | BusError::Timeout) => continue,
                Err(error) => return Err(error),
            };

            for name in names {
                if !is_media_service_name(&name) {
                    continue;
                }
                match self.name_owner_at(&destination, &name).await {
                    Ok(Some(name_owner)) if name_owner == owner => return Ok(Some(name)),
                    Ok(_) => {}
                    Err(BusError::RemoteError(_) | BusError::Timeout) => {}
                    Err(error) => return Err(error),
                }
            }
        }

        Ok(None)
    }

    /// Liste les noms connus d'un routeur avec `ListNames`.
    async fn list_names(&self, destination: &str) -> Result<Vec<String>, BusError> {
        let values = self
            .bus
            .proxy_object(destination, DBUS_PATH)
            .call_method_with_timeout(DBUS_INTERFACE, "ListNames", "", &[], NAME_QUERY_TIMEOUT)
            .await?;

        match values.as_slice() {
            [Value::Array { values, .. }] => Ok(values
                .iter()
                .filter_map(|value| match value {
                    Value::String(name) => Some(name.clone()),
                    _ => None,
                })
                .collect()),
            _ => Ok(Vec::new()),
        }
    }

    /// Résout le propriétaire unique d'un nom de service avec `GetNameOwner`.
    async fn name_owner(&self, name: &str) -> Result<Option<String>, BusError> {
        self.name_owner_at(DBUS_SERVICE, name).await
    }

    /// Résout un nom de service auprès d'un routeur donné.
    async fn name_owner_at(
        &self,
        destination: &str,
        name: &str,
    ) -> Result<Option<String>, BusError> {
        let result = self
            .bus
            .proxy_object(destination, DBUS_PATH)
            .call_method_with_timeout(
                DBUS_INTERFACE,
                "GetNameOwner",
                "s",
                &[Value::String(name.to_owned())],
                NAME_QUERY_TIMEOUT,
            )
            .await;

        match result {
            Ok(values) => match values.as_slice() {
                [Value::String(owner)] => Ok(Some(owner.clone())),
                _ => Ok(None),
            },
            Err(BusError::RemoteError(_) | BusError::Timeout) => Ok(None),
            Err(error) => Err(error),
        }
    }
}

/// Renvoie le nom unique du démon du routeur qui a relayé `owner`.
///
/// Un device relayé porte un nom unique `:GUID.n` ; le démon de son routeur
/// répond sur `:GUID.1`. Les noms qui ne suivent pas ce format ne permettent
/// pas de retrouver le routeur.
fn relay_daemon_name(owner: &str) -> Option<String> {
    let (prefix, index) = owner.rsplit_once('.')?;
    if !prefix.starts_with(':') || index.parse::<u32>().is_err() {
        return None;
    }
    Some(format!("{prefix}.1"))
}

/// Indique si un nom annoncé peut correspondre à un endpoint média AllPlay.
fn is_media_service_name(name: &str) -> bool {
    name.starts_with(MEDIA_PLAYER_SERVICE)
        && name != MEDIA_PLAYER_SERVICE
        && !name.ends_with(".quiet")
}

/// Indique si une annonce expose l'objet média AllPlay.
fn has_media_object(announcement: &AboutAnnouncement) -> bool {
    announcement.objects.iter().any(|object| {
        object.path == MEDIA_PLAYER_PATH
            && object
                .interfaces
                .iter()
                .any(|interface| interface == MEDIA_PLAYER_INTERFACE)
    })
}

/// Appelle `GetPlayerInfo` sur la session ouverte.
async fn get_player_info(
    bus: &BusAttachment,
    destination: &str,
    session_id: u32,
) -> Result<(String, Vec<String>, i32, ZoneInfo), BusError> {
    MediaPlayerClient::for_service(bus, destination)
        .with_session_id(session_id)
        .get_player_info()
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use allplay_client_base::alljoyn::AboutObjectDescription;

    fn announcement(sender: &str, interface: &str) -> AboutAnnouncement {
        AboutAnnouncement {
            sender: sender.to_owned(),
            version: 1,
            session_port: 1,
            objects: vec![AboutObjectDescription {
                path: MEDIA_PLAYER_PATH.to_owned(),
                interfaces: vec![interface.to_owned()],
            }],
            metadata: Default::default(),
        }
    }

    #[test]
    fn media_service_names_are_filtered() {
        assert!(is_media_service_name("net.allplay.MediaPlayer.iabcd"));
        assert!(!is_media_service_name(MEDIA_PLAYER_SERVICE));
        assert!(!is_media_service_name(
            "net.allplay.MediaPlayer.iabcd.quiet"
        ));
        assert!(!is_media_service_name("org.example.Service"));
    }

    #[test]
    fn only_the_media_object_is_recognised() {
        assert!(has_media_object(&announcement(
            ":1.1",
            MEDIA_PLAYER_INTERFACE
        )));
        assert!(!has_media_object(&announcement(
            ":1.1",
            "org.example.Other"
        )));
    }

    #[test]
    fn a_relayed_name_points_to_its_router_daemon() {
        assert_eq!(
            relay_daemon_name(":7nt-S0Yk.6").as_deref(),
            Some(":7nt-S0Yk.1")
        );
        assert_eq!(relay_daemon_name(":1.1").as_deref(), Some(":1.1"));
        assert_eq!(relay_daemon_name("org.example.Player"), None);
        assert_eq!(relay_daemon_name(":7nt-S0Yk.x"), None);
    }
}
