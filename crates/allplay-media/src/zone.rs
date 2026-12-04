// SPDX-License-Identifier: BSL-1.0
//! Répertoire des zones AllPlay reconstruit à partir des lecteurs découverts.

use std::collections::BTreeMap;

use crate::{Player, PlayerId};

/// Identifiant de la zone spéciale qui regroupe les lecteurs orphelins.
pub const NO_ZONE_ID: &str = "NoZone";

/// Une zone AllPlay possédant un lecteur maître identifié.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Zone {
    zone_id: String,
    lead: Player,
    slaves: Vec<Player>,
}

impl Zone {
    /// Identifiant de zone rapporté par le lecteur maître.
    ///
    /// Si les lecteurs d'une même zone rapportent des identifiants différents,
    /// celui du maître fait foi.
    pub fn zone_id(&self) -> &str {
        &self.zone_id
    }

    /// Lecteur maître de la zone.
    pub fn lead(&self) -> &Player {
        &self.lead
    }

    /// Lecteurs esclaves, triés par identité.
    pub fn slaves(&self) -> &[Player] {
        &self.slaves
    }

    /// Indique si la zone ne contient aucun esclave.
    pub fn is_empty(&self) -> bool {
        self.slaves.is_empty()
    }
}

/// Zone spéciale qui regroupe les lecteurs dont le maître n'a pas encore été
/// découvert.
///
/// Elle existe dès la création de [`Zones`], même vide. Dès qu'un maître est
/// découvert, ses esclaves en sont retirés et rattachés à leur zone réelle.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NoZone {
    players: Vec<Player>,
}

impl NoZone {
    /// Identifiant de la zone spéciale.
    pub fn id(&self) -> &'static str {
        NO_ZONE_ID
    }

    /// Lecteurs orphelins, triés par identité.
    pub fn players(&self) -> &[Player] {
        &self.players
    }

    /// Indique si aucun lecteur n'est orphelin.
    pub fn is_empty(&self) -> bool {
        self.players.is_empty()
    }

    /// Nombre de lecteurs orphelins.
    pub fn len(&self) -> usize {
        self.players.len()
    }
}

/// Répertoire des lecteurs et des zones AllPlay.
///
/// Les zones sont recalculées à chaque insertion ou suppression : une zone
/// existe dès qu'un lecteur maître est connu, et un lecteur esclave est
/// rattaché à la zone de son maître seulement si ce maître est déjà présent.
/// Sinon il reste dans [`NoZone`].
///
/// # Exemple
///
/// ```
/// use allplay_media::{
///     Player, PlayerId, PlayerInfo, PlayerZone, Zones,
/// };
///
/// fn player(id: &str, lead: Option<&str>) -> Player {
///     Player {
///         id: PlayerId::new(id),
///         service_name: id.to_owned(),
///         unique_name: format!(":{id}"),
///         session_port: 1,
///         session_id: 1,
///         info: PlayerInfo {
///             display_name: id.to_owned(),
///             capabilities: Vec::new(),
///             maximum_volume: 100,
///         },
///         zone: PlayerZone {
///             zone_id: "zone".to_owned(),
///             timestamp: 0,
///             lead: lead.map(PlayerId::new),
///         },
///     }
/// }
///
/// let mut zones = Zones::new();
/// zones.insert(player("net.allplay.MediaPlayer.ilead", None));
/// zones.insert(player("net.allplay.MediaPlayer.islave", Some("net.allplay.MediaPlayer.ilead")));
///
/// assert_eq!(zones.zones().len(), 1);
/// assert_eq!(zones.zones()[0].lead().id.as_str(), "lead");
/// assert_eq!(
///     zones.zones()[0].lead().service_name,
///     "net.allplay.MediaPlayer.ilead"
/// );
/// assert_eq!(zones.zones()[0].slaves()[0].id.as_str(), "slave");
/// assert!(zones.no_zone().is_empty());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Zones {
    players: BTreeMap<PlayerId, Player>,
    no_zone: NoZone,
    zones: Vec<Zone>,
}

impl Zones {
    /// Crée un répertoire vide, avec une [`NoZone`] déjà présente.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insère ou met à jour un lecteur, puis recalcule les zones.
    ///
    /// Renvoie l'ancienne valeur associée à la même identité, si elle existait.
    pub fn insert(&mut self, player: Player) -> Option<Player> {
        let previous = self.players.insert(player.id.clone(), player);
        self.rebuild();
        previous
    }

    /// Retire un lecteur et recalcule les zones.
    pub fn remove(&mut self, id: &PlayerId) -> Option<Player> {
        let removed = self.players.remove(id);
        if removed.is_some() {
            self.rebuild();
        }
        removed
    }

    /// Renvoie un lecteur par son identité.
    pub fn player(&self, id: &PlayerId) -> Option<&Player> {
        self.players.get(id)
    }

    /// Parcourt tous les lecteurs connus, triés par identité.
    pub fn players(&self) -> impl Iterator<Item = &Player> {
        self.players.values()
    }

    /// Renvoie la zone spéciale des lecteurs orphelins.
    pub fn no_zone(&self) -> &NoZone {
        &self.no_zone
    }

    /// Renvoie les zones possédant un maître, triées par identité du maître.
    pub fn zones(&self) -> &[Zone] {
        &self.zones
    }

    /// Renvoie la zone menée par `lead`, si elle existe.
    pub fn zone(&self, lead: &PlayerId) -> Option<&Zone> {
        self.zones.iter().find(|zone| zone.lead.id == *lead)
    }

    /// Recalcule les zones à partir de l'ensemble des lecteurs connus.
    fn rebuild(&mut self) {
        let leads: Vec<PlayerId> = self
            .players
            .values()
            .filter(|player| player.is_lead())
            .map(|player| player.id.clone())
            .collect();

        self.zones = leads
            .iter()
            .map(|lead_id| {
                let lead = self
                    .players
                    .get(lead_id)
                    .expect("le maître vient d'être collecté")
                    .clone();
                let slaves = self
                    .players
                    .values()
                    .filter(|player| player.zone.lead.as_ref() == Some(lead_id))
                    .cloned()
                    .collect();
                Zone {
                    zone_id: lead.zone.zone_id.clone(),
                    lead,
                    slaves,
                }
            })
            .collect();

        let orphans = self
            .players
            .values()
            .filter(|player| {
                !player.is_lead()
                    && player
                        .zone
                        .lead
                        .as_ref()
                        .is_none_or(|lead| !leads.contains(lead))
            })
            .cloned()
            .collect();

        self.no_zone = NoZone { players: orphans };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PlayerInfo, PlayerZone};

    fn player(id: &str, lead: Option<&str>) -> Player {
        Player {
            id: PlayerId::new(id),
            service_name: id.to_owned(),
            unique_name: format!(":{id}"),
            session_port: 1,
            session_id: 1,
            info: PlayerInfo {
                display_name: id.to_owned(),
                capabilities: Vec::new(),
                maximum_volume: 100,
            },
            zone: PlayerZone {
                zone_id: "zone".to_owned(),
                timestamp: 0,
                lead: lead.map(PlayerId::new),
            },
        }
    }

    fn ids(players: &[Player]) -> Vec<&str> {
        players.iter().map(|player| player.id.as_str()).collect()
    }

    #[test]
    fn new_directory_has_an_empty_no_zone() {
        let zones = Zones::new();

        assert!(zones.zones().is_empty());
        assert!(zones.no_zone().is_empty());
        assert_eq!(zones.no_zone().id(), NO_ZONE_ID);
    }

    #[test]
    fn a_lead_creates_a_zone_and_collects_its_slaves() {
        let mut zones = Zones::new();
        zones.insert(player("lead", None));
        zones.insert(player("slave-1", Some("lead")));
        zones.insert(player("slave-2", Some("lead")));

        assert!(zones.no_zone().is_empty());
        assert_eq!(zones.zones().len(), 1);
        assert_eq!(zones.zones()[0].lead().id.as_str(), "lead");
        assert_eq!(ids(zones.zones()[0].slaves()), ["slave-1", "slave-2"]);
    }

    #[test]
    fn slaves_wait_in_no_zone_until_their_lead_is_discovered() {
        let mut zones = Zones::new();
        zones.insert(player("slave", Some("lead")));

        assert_eq!(ids(zones.no_zone().players()), ["slave"]);
        assert!(zones.zones().is_empty());

        zones.insert(player("lead", None));

        assert!(zones.no_zone().is_empty());
        assert_eq!(zones.zones().len(), 1);
        assert_eq!(ids(zones.zones()[0].slaves()), ["slave"]);
    }

    #[test]
    fn an_orphan_stays_in_no_zone_when_another_lead_exists() {
        let mut zones = Zones::new();
        zones.insert(player("lead", None));
        zones.insert(player("slave", Some("lead")));
        zones.insert(player("orphan", Some("other-lead")));

        assert_eq!(ids(zones.no_zone().players()), ["orphan"]);
        assert_eq!(ids(zones.zones()[0].slaves()), ["slave"]);
    }

    #[test]
    fn zones_are_independent() {
        let mut zones = Zones::new();
        zones.insert(player("lead-1", None));
        zones.insert(player("lead-2", None));
        zones.insert(player("slave-2", Some("lead-2")));
        zones.insert(player("slave-1", Some("lead-1")));

        assert_eq!(zones.zones().len(), 2);
        assert_eq!(
            ids(zones.zone(&PlayerId::new("lead-1")).unwrap().slaves()),
            ["slave-1"]
        );
        assert_eq!(
            ids(zones.zone(&PlayerId::new("lead-2")).unwrap().slaves()),
            ["slave-2"]
        );
    }

    #[test]
    fn removing_a_lead_releases_its_slaves_to_no_zone() {
        let mut zones = Zones::new();
        zones.insert(player("lead", None));
        zones.insert(player("slave", Some("lead")));

        zones.remove(&PlayerId::new("lead"));

        assert!(zones.zones().is_empty());
        assert_eq!(ids(zones.no_zone().players()), ["slave"]);
    }

    #[test]
    fn removing_a_slave_updates_its_zone() {
        let mut zones = Zones::new();
        zones.insert(player("lead", None));
        zones.insert(player("slave", Some("lead")));

        zones.remove(&PlayerId::new("slave"));

        assert!(zones.zones()[0].slaves().is_empty());
        assert!(zones.no_zone().is_empty());
    }

    #[test]
    fn a_slave_can_move_to_another_zone() {
        let mut zones = Zones::new();
        zones.insert(player("lead-1", None));
        zones.insert(player("lead-2", None));
        zones.insert(player("slave", Some("lead-1")));

        zones.insert(player("slave", Some("lead-2")));

        assert!(zones.zone(&PlayerId::new("lead-1")).unwrap().is_empty());
        assert_eq!(
            ids(zones.zone(&PlayerId::new("lead-2")).unwrap().slaves()),
            ["slave"]
        );
    }

    #[test]
    fn a_changed_instance_suffix_does_not_split_a_zone() {
        let mut zones = Zones::new();
        zones.insert(player("net.allplay.MediaPlayer.ilead", None));
        zones.insert(player(
            "net.allplay.MediaPlayer.islave.rJbu4-1XG",
            Some("net.allplay.MediaPlayer.ilead.rLX4G7Uzl"),
        ));

        assert!(zones.no_zone().is_empty());
        assert_eq!(zones.zones().len(), 1);
        assert_eq!(zones.zones()[0].lead().id.as_str(), "lead");
        assert_eq!(ids(zones.zones()[0].slaves()), ["slave"]);
    }

    #[test]
    fn a_lead_demoted_to_slave_releases_its_former_slaves() {
        let mut zones = Zones::new();
        zones.insert(player("lead", None));
        zones.insert(player("slave", Some("lead")));
        zones.insert(player("other-lead", None));

        zones.insert(player("lead", Some("other-lead")));

        assert!(zones.zone(&PlayerId::new("lead")).is_none());
        assert_eq!(ids(zones.no_zone().players()), ["slave"]);
        assert_eq!(
            ids(zones.zone(&PlayerId::new("other-lead")).unwrap().slaves()),
            ["lead"]
        );
    }

    #[test]
    fn inserting_the_same_player_updates_it() {
        let mut zones = Zones::new();
        zones.insert(player("lead", None));

        let mut updated = player("lead", None);
        updated.info.display_name = "Salon".to_owned();
        zones.insert(updated);

        assert_eq!(zones.zones().len(), 1);
        assert_eq!(zones.zones()[0].lead().info.display_name, "Salon");
        assert_eq!(zones.players().count(), 1);
    }

    #[test]
    fn zone_id_comes_from_the_lead() {
        let mut zones = Zones::new();
        let mut lead = player("lead", None);
        lead.zone.zone_id = "lead-zone".to_owned();
        zones.insert(lead);

        assert_eq!(zones.zones()[0].zone_id(), "lead-zone");
    }
}
