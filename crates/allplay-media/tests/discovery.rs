// SPDX-License-Identifier: BSL-1.0
//! Vérifie la découverte réelle contre un routeur AllJoyn en mémoire.

use std::net::SocketAddr;
use std::time::Duration;

use allplay_client_base::alljoyn::{
    AboutAnnouncementReceiver, AllJoynVariant, BusAttachment, DiscoveryEvent, DiscoveryReceiver,
    FindAdvertisedNameReply, Router, SessionPortEvent,
};
use allplay_client_base::constants::MEDIA_PLAYER_SERVICE;
use allplay_client_base::types::ZoneInfo;
use allplay_media::{Discovery, Zones};
use allplay_server_base::{
    HandlerResult, McuHandler, MediaPlayerHandler, MediaPlayerService, VolumeHandler,
    ZoneManagerHandler,
};

struct Device {
    display_name: &'static str,
    zone: ZoneInfo,
}

impl MediaPlayerHandler for Device {
    async fn get_player_info(&self) -> HandlerResult<(String, Vec<String>, i32, ZoneInfo)> {
        Ok((
            self.display_name.to_owned(),
            vec!["audio".to_owned()],
            100,
            self.zone.clone(),
        ))
    }

    async fn version(&self) -> HandlerResult<u16> {
        Ok(1)
    }
}

impl ZoneManagerHandler for Device {}
impl McuHandler for Device {}
impl VolumeHandler for Device {}

async fn connect(address: SocketAddr) -> BusAttachment {
    let bus = BusAttachment::new();
    bus.connect_tcp(address)
        .await
        .expect("connexion au routeur");
    bus
}

fn spawn_device(
    address: SocketAddr,
    name: &'static str,
    display_name: &'static str,
    zone: ZoneInfo,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let bus = connect(address).await;
        let service = MediaPlayerService::new(Device { display_name, zone });
        let registration = service
            .register_alljoyn_as(&bus, name)
            .await
            .expect("enregistrement du service");
        let mut sessions = registration.sessions;

        loop {
            tokio::select! {
                message = bus.receive() => {
                    let message = match message {
                        Ok(message) => message,
                        Err(_) => break,
                    };
                    service
                        .dispatch_alljoyn(&bus, &message)
                        .await
                        .expect("traitement AllJoyn");
                }
                event = sessions.recv() => {
                    match event {
                        Ok(SessionPortEvent::JoinRequested(request)) => {
                            sessions
                                .respond_to_join(&request, true)
                                .await
                                .expect("acceptation de session");
                        }
                        Ok(_) => {}
                        Err(_) => break,
                    }
                }
            }
        }
    })
}

async fn wait_for<F>(
    discovery: &mut Discovery<'_>,
    discovery_events: &mut DiscoveryReceiver,
    announcements: &mut AboutAnnouncementReceiver,
    mut predicate: F,
) where
    F: FnMut(&Zones) -> bool,
{
    tokio::time::timeout(Duration::from_secs(5), async {
        while !predicate(discovery.zones()) {
            tokio::select! {
                event = discovery_events.recv() => {
                    match event.expect("événement de découverte") {
                        DiscoveryEvent::FoundAdvertisedName { name, .. } => {
                            discovery
                                .ingest_advertised_name(&name)
                                .await
                                .expect("nom annoncé");
                        }
                        DiscoveryEvent::LostAdvertisedName { name, .. } => {
                            discovery
                                .forget_advertised_name(&name)
                                .await
                                .expect("nom perdu");
                        }
                    }
                }
                announcement = announcements.recv() => {
                    discovery
                        .ingest_announcement(announcement.expect("annonce About"))
                        .await
                        .expect("annonce About");
                }
            }
        }
    })
    .await
    .expect("délai de découverte dépassé");
}

#[tokio::test(flavor = "current_thread")]
async fn discovery_builds_a_zone_and_moves_orphans() {
    let router = Router::bind("127.0.0.1:0").await.expect("routeur");
    let address = router.local_addr().expect("adresse du routeur");
    let router_task = tokio::spawn(router.run());

    let controller = connect(address).await;
    let mut announcements = controller.subscribe_about_announcements();
    controller.who_implements().await.expect("WhoImplements");
    let (reply, mut discovery_events) = controller
        .find_advertised_name(MEDIA_PLAYER_SERVICE)
        .await
        .expect("FindAdvertisedName");
    assert!(
        matches!(
            reply,
            FindAdvertisedNameReply::Success | FindAdvertisedNameReply::AlreadyDiscovering
        ),
        "découverte refusée : {reply:?}"
    );

    let mut discovery = Discovery::new(&controller);

    // L'esclave est découvert seul : son maître n'existe pas encore.
    let slave = spawn_device(
        address,
        "net.allplay.MediaPlayer.iefgh",
        "Cuisine",
        ZoneInfo {
            zone_id: "zone-abcd".to_owned(),
            timestamp: 1,
            lead_player: AllJoynVariant::new("net.allplay.MediaPlayer.iabcd".to_owned())
                .expect("variant"),
        },
    );
    wait_for(
        &mut discovery,
        &mut discovery_events,
        &mut announcements,
        |zones| zones.zones().is_empty() && zones.no_zone().len() == 1,
    )
    .await;

    // Le maître arrive : l'esclave doit quitter NoZone pour sa zone.
    let lead = spawn_device(
        address,
        "net.allplay.MediaPlayer.iabcd",
        "Salon",
        ZoneInfo {
            zone_id: "zone-abcd".to_owned(),
            timestamp: 2,
            lead_player: AllJoynVariant::new(0u32).expect("variant"),
        },
    );
    wait_for(
        &mut discovery,
        &mut discovery_events,
        &mut announcements,
        |zones| {
            zones.no_zone().is_empty()
                && zones.zones().len() == 1
                && zones.zones()[0].lead().id.as_str() == "abcd"
                && zones.zones()[0].lead().service_name == "net.allplay.MediaPlayer.iabcd"
                && zones.zones()[0].slaves().len() == 1
                && zones.zones()[0].slaves()[0].id.as_str() == "efgh"
                && zones.zones()[0].slaves()[0].service_name == "net.allplay.MediaPlayer.iefgh"
        },
    )
    .await;

    let zone = &discovery.zones().zones()[0];
    assert_eq!(zone.zone_id(), "zone-abcd");
    assert_eq!(zone.lead().info.display_name, "Salon");
    assert_eq!(zone.slaves()[0].info.display_name, "Cuisine");

    // Le maître disparaît : sa zone est dissoute et l'esclave redevient
    // orphelin jusqu'à la prochaine découverte d'un maître.
    lead.abort();
    wait_for(
        &mut discovery,
        &mut discovery_events,
        &mut announcements,
        |zones| zones.zones().is_empty() && zones.no_zone().len() == 1,
    )
    .await;

    slave.abort();
    router_task.abort();
}
