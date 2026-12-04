// SPDX-License-Identifier: BSL-1.0
//! Découvre les lecteurs AllPlay puis affiche l'arborescence des zones.
//!
//! L'adresse du routeur AllJoyn peut être passée en argument ; par défaut,
//! l'exemple utilise `127.0.0.1:9955`.
//!
//! ```sh
//! cargo run -p allplay-media --example discover_zones
//! cargo run -p allplay-media --example discover_zones -- 192.0.2.10:9955
//! ```

use std::error::Error;
use std::time::Duration;

use allplay_media::alljoyn::BusAttachment;
use allplay_media::{Discovery, Player, Zones};

/// Durée de découverte avant l'affichage du résultat.
const DISCOVERY_DURATION: Duration = Duration::from_secs(5);

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let address = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:9955".to_owned());

    let bus = BusAttachment::new();
    bus.connect_tcp(address.as_str()).await?;
    println!("Découverte AllPlay sur {address} pendant 5 secondes...\n");

    let mut discovery = Discovery::new(&bus);
    let discovery_result = tokio::time::timeout(DISCOVERY_DURATION, discovery.run(|_| {})).await;

    print_zones(discovery.zones());

    match discovery_result {
        Err(_) => Ok(()),
        Ok(Ok(())) => Ok(()),
        Ok(Err(error)) => Err(error.into()),
    }
}

/// Affiche les zones connues sous forme d'arborescence.
fn print_zones(zones: &Zones) {
    let known_players = zones.players().count();
    println!(
        "Résultat : {} lecteur(s), {} zone(s) avec maître, {} orphelin(s)\n",
        known_players,
        zones.zones().len(),
        zones.no_zone().len()
    );

    if known_players == 0 {
        println!("Aucun lecteur AllPlay découvert.");
        return;
    }

    for zone in zones.zones() {
        println!("├── Zone {}", zone.zone_id());
        println!("│   ├── Maître : {}", player_label(zone.lead()));

        if zone.slaves().is_empty() {
            println!("│   └── Esclaves : aucun");
        } else {
            for (index, slave) in zone.slaves().iter().enumerate() {
                let branch = if index + 1 == zone.slaves().len() {
                    "└──"
                } else {
                    "├──"
                };
                println!("│   {branch} Esclave : {}", player_label(slave));
            }
        }
    }

    if zones.no_zone().is_empty() {
        println!("└── NoZone : aucun orphelin");
    } else {
        println!("└── NoZone :");
        for (index, player) in zones.no_zone().players().iter().enumerate() {
            let branch = if index + 1 == zones.no_zone().players().len() {
                "└──"
            } else {
                "├──"
            };
            let expected_lead = player
                .lead()
                .map(|lead| lead.device_id())
                .unwrap_or("inconnu");
            println!(
                "    {branch} Orphelin : {} (maître attendu : {expected_lead})",
                player_label(player)
            );
        }
    }

    print_service_names(zones);
}

/// Affiche les noms de service AllJoyn complets des lecteurs.
///
/// Deux relevés séparés par un redémarrage du lecteur permettent de vérifier
/// la stabilité du nom : le `deviceId` devrait rester identique, tandis que le
/// suffixe d'instance ajouté par certains devices peut changer.
fn print_service_names(zones: &Zones) {
    println!("\nNoms de service AllJoyn observés :");
    for player in zones.players() {
        println!("  {} : {}", player.info.display_name, player.service_name);
        println!("      destination de session : {}", player.unique_name);
    }
}

/// Formate un lecteur avec son nom d'affichage et son identifiant de device.
fn player_label(player: &Player) -> String {
    format!("{} [{}]", player.info.display_name, player.id.device_id())
}
