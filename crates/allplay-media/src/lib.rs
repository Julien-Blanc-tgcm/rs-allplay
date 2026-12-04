// SPDX-License-Identifier: BSL-1.0
//! Gestion de haut niveau des zones AllPlay à partir de la découverte AllJoyn.
//!
//! Le crate [`allplay_client_base`] fournit les clients typés des interfaces exposées par
//! un device AllPlay. `allplay-media` les combine pour reconstruire le
//! découpage en zones d'un réseau multi-room :
//!
//! * chaque lecteur est identifié par son `deviceId`, extrait de son nom de
//!   service bien connu `net.allplay.MediaPlayer.i<deviceId>` ;
//! * un lecteur qui est maître de sa zone crée une [`Zone`] ;
//! * un lecteur esclave est rattaché à la zone de son maître si celui-ci a déjà
//!   été découvert, sinon il reste dans la zone spéciale [`NoZone`] ;
//! * dès qu'un maître est découvert, ses esclaves quittent [`NoZone`] et
//!   rejoignent sa zone.
//!
//! Le répertoire [`Zones`] est indépendant du transport : il peut être rempli
//! manuellement ou par [`Discovery`], qui écoute les annonces AllJoyn et appelle
//! `GetPlayerInfo` sur chaque lecteur.
//!
//! # Exemple
//!
//! ```
//! use allplay_media::{Player, PlayerId, PlayerInfo, PlayerZone, Zones};
//!
//! let lead = Player {
//!     id: PlayerId::new("net.allplay.MediaPlayer.iabcd"),
//!     service_name: "net.allplay.MediaPlayer.iabcd".to_owned(),
//!     unique_name: ":1.1".to_owned(),
//!     session_port: 1,
//!     session_id: 1,
//!     info: PlayerInfo {
//!         display_name: "Salon".to_owned(),
//!         capabilities: Vec::new(),
//!         maximum_volume: 100,
//!     },
//!     zone: PlayerZone {
//!         zone_id: "zone-salon".to_owned(),
//!         timestamp: 0,
//!         lead: None,
//!     },
//! };
//!
//! let slave = Player {
//!     id: PlayerId::new("net.allplay.MediaPlayer.iefgh"),
//!     service_name: "net.allplay.MediaPlayer.iefgh".to_owned(),
//!     unique_name: ":1.2".to_owned(),
//!     session_port: 1,
//!     session_id: 2,
//!     info: PlayerInfo {
//!         display_name: "Cuisine".to_owned(),
//!         capabilities: Vec::new(),
//!         maximum_volume: 100,
//!     },
//!     zone: PlayerZone {
//!         zone_id: "zone-salon".to_owned(),
//!         timestamp: 0,
//!         lead: Some(PlayerId::new("net.allplay.MediaPlayer.iabcd")),
//!     },
//! };
//!
//! let mut zones = Zones::new();
//! zones.insert(slave);
//! assert_eq!(zones.no_zone().len(), 1); // le maître n'est pas encore connu
//!
//! zones.insert(lead);
//! assert!(zones.no_zone().is_empty());
//! assert_eq!(zones.zones()[0].slaves()[0].info.display_name, "Cuisine");
//! ```
//!
//! # Réutilisation
//!
//! Le crate réexporte [`allplay_client_base`] et [`alljoyn`] pour éviter aux applications de
//! déclarer les mêmes dépendances. Les clients média sont également réexportés
//! pour être obtenus directement depuis un [`Player`] :
//!
//! ```no_run
//! # use allplay_media::{alljoyn::BusAttachment, Player};
//! # fn example(bus: &BusAttachment, player: &Player) {
//! let client = player.media_player(bus);
//! let zones = player.zone_manager(bus);
//! let volume = player.volume(bus);
//! # let _ = (client, zones, volume);
//! # }
//! ```

pub use allplay_client_base;
pub use allplay_client_base::alljoyn;
pub use allplay_client_base::{McuClient, MediaPlayerClient, VolumeClient, ZoneManagerClient};

mod discovery;
mod player;
mod zone;

pub use discovery::{Discovery, DiscoveryError};
pub use player::{Player, PlayerId, PlayerInfo, PlayerZone, PLAYER_NAME_PREFIX};
pub use zone::{NoZone, Zone, Zones, NO_ZONE_ID};
