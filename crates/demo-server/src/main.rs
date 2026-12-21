// SPDX-License-Identifier: BSL-1.0
//! Lecteur AllPlay factice pour observer le protocole des zones.
//!
//! Le binaire enregistre un endpoint média (port de session `1`) et, sauf
//! demande contraire, un endpoint système (port `1000`), puis trace tous les
//! messages AllJoyn entrants. Une console sur l'entrée standard permet de
//! provoquer une création de zone ou de rejoindre la zone d'un lecteur réel.
//!
//! Voir `README.md` pour le déroulé des expériences.

mod about;
mod capture;
mod cli;
mod device;
mod trace;

use std::collections::HashMap;
use std::error::Error;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::sync::mpsc;

use allplay_server_base::alljoyn::names::{
    ACCEPT_SESSION_MEMBER, ALLJOYN_BUS_PEER_PATH, ALLJOYN_BUS_SESSION_SERVICE,
    DBUS_ERROR_UNKNOWN_OBJECT,
};
use allplay_server_base::alljoyn::{
    BusAttachment, BusError, HeaderField, Message, MessageType, SessionOptions, SessionPortEvent,
    SessionPortReceiver, Value, HEADER_FIELD_INTERFACE, HEADER_FIELD_MEMBER, HEADER_FIELD_PATH,
    HEADER_FIELD_SENDER,
};
use allplay_server_base::allplay_client_base::constants::{
    MCU_SYSTEM_PORT, MEDIA_PLAYER_PATH, MEDIA_PLAYER_PORT, MEDIA_PLAYER_SERVICE,
    ZONE_MANAGER_INTERFACE,
};
use allplay_server_base::allplay_client_base::{MediaPlayerClient, ZoneManagerClient};
use allplay_server_base::{MediaPlayerService, SystemService, ZoneManagerHandler};

use crate::about::{MEDIA_APP_NAME, SYSTEM_APP_NAME};
use crate::cli::{short_token, Options, SetZoneLeadMode};
use crate::device::{device_id_of_service, Device, DeviceEvent, ZoneSnapshot};
use crate::trace::Tracer;

/// Nom du démon D-Bus exposé par le routeur AllJoyn.
const DBUS_SERVICE: &str = "org.freedesktop.DBus";
/// Chemin du démon D-Bus.
const DBUS_PATH: &str = "/org/freedesktop/DBus";
/// Interface du démon D-Bus.
const DBUS_INTERFACE: &str = "org.freedesktop.DBus";
/// Délai maximal accordé à une interrogation de noms.
const NAME_QUERY_TIMEOUT: Duration = Duration::from_millis(1500);
/// Préfixe des noms de service média AllPlay.
const PLAYER_NAME_PREFIX: &str = "net.allplay.MediaPlayer.i";
/// Ports de session supplémentaires exposés par un lecteur réel.
///
/// Le relevé d'introspection d'un lecteur AllPlay (`introspection/README.md`)
/// montre les mêmes objets (`net.allplay.MediaPlayer`, `net.allplay.ZoneManager`)
/// sur les ports de session 1, 2 et 3. Le meneur de zone ouvre sa session sur
/// le port 2 pour joindre un esclave : si ce port n'est pas lié, le routeur
/// répond `NO_SESSION` et `SetZoneLead` n'est jamais envoyé.
const EXTRA_MEDIA_SESSION_PORTS: [u16; 2] = [2, 3];

/// Identifiant de device d'un meneur, extrait de son nom de service média.
///
/// Un vrai esclave renvoie `leadPlayer` sous cette forme ; on la conserve donc
/// dans l'état local plutôt que le nom complet.
fn lead_device_id(lead: &str) -> String {
    device_id_of_service(lead).unwrap_or_else(|| lead.to_owned())
}

/// Résultat d'une opération lancée en tâche de fond.
///
/// Les appels sortants (`CreateZone`, `SetZoneLead`) peut bloquer longtemps :
/// le meneur peut, avant de répondre, ouvrir une session vers ce lecteur et lui
/// envoyer `SetZoneLead`. La boucle principale doit donc rester libre de
/// traiter les messages entrants pendant ce temps.
enum BackgroundOutcome {
    /// La jonction à une zone distante a réussi.
    Joined {
        /// Meneur rejoint.
        lead: String,
        /// Session ouverte vers le meneur.
        session: u32,
    },
    /// La jonction à une zone distante a échoué.
    JoinFailed {
        /// Meneur visé.
        lead: String,
        /// Cause de l'échec.
        error: String,
    },
    /// Les horodatages renvoyés par les esclaves sont arrivés.
    SlavesProbed {
        /// Horodatage renvoyé par chaque esclave.
        timestamps: HashMap<String, i32>,
        /// Session ouverte vers chaque esclave, pour lui adresser des signaux
        /// de zone (`SlaveState`) comme le fait un vrai meneur.
        sessions: HashMap<String, u32>,
    },
    /// La libération d'une zone distante est terminée.
    Released {
        /// Meneur visé.
        lead: String,
        /// Erreur éventuelle.
        error: Option<String>,
    },
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let Some(options) = parse_options() else {
        return Ok(());
    };
    run(options).await
}

fn parse_options() -> Option<Options> {
    match Options::parse(std::env::args().skip(1)) {
        Ok(Some(options)) => Some(options),
        Ok(None) => {
            // L'aide est demandée explicitement : elle doit être affichée,
            // sinon `--help` termine silencieusement sans rien montrer.
            println!("{}", Options::help());
            None
        }
        Err(error) => {
            eprintln!("{error}\n\n{}", Options::help());
            std::process::exit(2);
        }
    }
}

async fn run(options: Options) -> Result<(), Box<dyn Error>> {
    let tracer = Tracer::new();

    // Un lecteur AllPlay physique expose deux endpoints AllJoyn distincts :
    // le média sur le port `1` et le système sur le port `1000`. Ce sont deux
    // connexions séparées, donc deux noms uniques. Une seule connexion ne
    // pourrait annoncer qu'un port à la fois : les clients indexent les
    // annonces `About` par nom unique et ne conserveraient que la première.
    let media_bus = Arc::new(BusAttachment::new());
    tracer.info(&format!("connexion au routeur AllJoyn {}", options.router));
    media_bus.connect_tcp(&options.router).await?;

    let system_bus = if options.system_endpoint {
        let bus = Arc::new(BusAttachment::new());
        match bus.connect_tcp(&options.router).await {
            Ok(()) => Some(bus),
            Err(error) => {
                tracer.info(&format!(
                    "connexion du bus système impossible : {error} (endpoint système désactivé)"
                ));
                None
            }
        }
    } else {
        None
    };

    let media_name = options.media_service_name();
    let system_name = options.system_service_name();
    // Les lecteurs réels identifient un membre de zone par le nom média sans
    // suffixe d'instance ; c'est cette forme qu'il faut annoncer à un meneur.
    let our_slave_name = options.media_service_base();
    let (event_tx, mut event_rx) = mpsc::unbounded_channel();
    let (outcome_tx, mut outcome_rx) = mpsc::unbounded_channel();

    let device = Device::new(
        options.display_name.clone(),
        options.device_id.clone(),
        media_name.clone(),
        options.zone_id.clone(),
        options.set_zone_lead_mode,
        event_tx,
        tracer.clone(),
    );
    let media = MediaPlayerService::new(device.clone());
    let system = SystemService::new(device.clone());
    let media_objects = MediaPlayerService::<Device>::alljoyn_object_descriptions();
    let system_objects = SystemService::<Device>::alljoyn_object_descriptions();

    // Annonce complète avant l'enregistrement : `register_service_objects`
    // émet sa propre annonce `About` (AppId + DefaultLanguage seulement) au
    // moment de l'enregistrement. Un client déjà abonné qui ne retient que la
    // première annonce d'un émetteur ne verrait donc jamais `AppName`. Émettre
    // la nôtre avant garantit que la première annonce reçue porte toute la
    // métadonnée (AppName, DeviceId, etc.).
    if let Err(error) = about::announce(
        &media_bus,
        &options,
        &media_objects,
        MEDIA_PLAYER_PORT,
        MEDIA_APP_NAME,
    )
    .await
    {
        tracer.info(&format!("annonce About initiale impossible : {error}"));
    }

    let media_registration = media.register_alljoyn_as(&media_bus, &media_name).await?;
    let mut media_sessions = media_registration.sessions;

    // Les objets sont liés au bus, pas au port de session : lier les ports 2 et
    // 3 suffit à exposer le même endpoint média sur les trois ports du device
    // réel.
    let mut extra_two = None;
    let mut extra_three = None;
    for port in EXTRA_MEDIA_SESSION_PORTS {
        match media_bus
            .bind_session_port(port, SessionOptions::default())
            .await
        {
            Ok((bound, receiver)) => {
                tracer.info(&format!(
                    "port de session média {bound} lié (mêmes objets que le port {MEDIA_PLAYER_PORT})"
                ));
                match bound {
                    2 => extra_two = Some(receiver),
                    3 => extra_three = Some(receiver),
                    _ => {}
                }
            }
            Err(error) => tracer.info(&format!(
                "liaison du port de session média {port} impossible : {error}"
            )),
        }
    }
    // Le lien `ALL_NAMES` doit être établi avant l'annonce `About` : c'est lui
    // qui fait importer nos noms par le routeur du meneur, et donc qui permet
    // au meneur de recevoir cette annonce et de nous identifier. Sans lui, le
    // meneur résout notre nom sur son propre bus (`NameHasNoOwner`) et
    // abandonne la session de zone sans envoyer `SetZoneLead`.
    let mut link_session: Option<u32> = None;
    if let Some(leader) = options.link.clone() {
        tracer.info(&format!("établissement du lien ALL_NAMES vers {leader}"));
        match link_names(&media_bus, &tracer, &leader).await {
            Some(session) => {
                tracer.info(&format!(
                    "lien ALL_NAMES actif vers {leader} (session {session})"
                ));
                link_session = Some(session);
            }
            None => tracer.info(&format!("lien ALL_NAMES vers {leader} impossible")),
        }
    }
    let _link_session = link_session;

    // Les routeurs AllJoyn conservent les signaux sessionless et les rejouent
    // aux abonnés tardifs : une seule annonce suffit pour la découverte. En
    // revanche, un meneur ne prend en compte l'esclave qu'après avoir traité
    // une annonce récente ; le scénario de zone (`--link`) réémet donc par
    // défaut toutes les 5 s. Réémettre fait créer puis détruire par le routeur
    // de référence un nouveau nom `org.alljoyn.sl…` à chaque émission, d'où
    // des Lost/FoundAdvertisedName en boucle chez les clients : on ne le fait
    // pas pour une simple découverte.
    let about_interval =
        options
            .about_interval
            .unwrap_or(if options.link.is_some() { 5 } else { 0 });
    if about_interval > 0 {
        let interval = Duration::from_secs(about_interval);
        let bus = Arc::clone(&media_bus);
        let options = options.clone();
        let tracer = tracer.clone();
        let objects = media_objects.clone();
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(interval);
            ticker.tick().await;
            loop {
                ticker.tick().await;
                if let Err(error) =
                    about::announce(&bus, &options, &objects, MEDIA_PLAYER_PORT, MEDIA_APP_NAME)
                        .await
                {
                    tracer.info(&format!("annonce About périodique impossible : {error}"));
                }
            }
        });
    }

    let mut system_sessions = match &system_bus {
        Some(bus) => match system.register_alljoyn_as(bus, &system_name).await {
            Ok(registration) => Some(registration.sessions),
            Err(error) => {
                tracer.info(&format!(
                    "endpoint système non enregistré : {error} (le reste continue)"
                ));
                None
            }
        },
        None => None,
    };
    if let (Some(bus), true) = (&system_bus, system_sessions.is_some()) {
        if let Err(error) = about::announce(
            bus,
            &options,
            &system_objects,
            MCU_SYSTEM_PORT,
            SYSTEM_APP_NAME,
        )
        .await
        {
            tracer.info(&format!("annonce About système impossible : {error}"));
        }
    }

    tracer.info(&format!(
        "endpoint média : {media_name} (port de session {MEDIA_PLAYER_PORT})"
    ));
    if system_sessions.is_some() {
        tracer.info(&format!(
            "endpoint système : {system_name} (port de session {})",
            allplay_server_base::system::SystemService::<Device>::SESSION_PORT
        ));
    }
    tracer.info(&format!(
        "identité : deviceId={}, zone initiale={}",
        options.device_id, options.zone_id
    ));
    tracer.info(&format!(
        "interprétation de SetZoneLead : {:?}",
        options.set_zone_lead_mode
    ));

    if options.passive {
        tracer.info(
            "mode passif : ni recherche de noms ni abonnement aux signaux (aucun lien sortant)",
        );
    } else {
        match media_bus.who_implements().await {
            Ok(()) => tracer.info("abonnement About média activé (WhoImplements)"),
            Err(error) => tracer.info(&format!("abonnement About média impossible : {error}")),
        }
        subscribe_zone_signals(&media_bus, &tracer).await;
        if let (Some(bus), true) = (&system_bus, system_sessions.is_some()) {
            match bus.who_implements().await {
                Ok(()) => tracer.info("abonnement About système activé (WhoImplements)"),
                Err(error) => {
                    tracer.info(&format!("abonnement About système impossible : {error}"))
                }
            }
        }
    }

    if options.capture_ports.is_empty() {
        tracer.info("écoute des ports annexes désactivée");
    } else {
        tracer.info(&format!(
            "écoute des ports annexes : {:?} (TCP et UDP)",
            options.capture_ports
        ));
        capture::start(&options.capture_ports, &tracer);
    }

    // Le routeur local n'importe les noms des lecteurs relayés qu'après une
    // recherche `FindAdvertisedName`. Le récepteur est conservé jusqu'à la
    // déconnexion : c'est lui qui maintient la recherche active. En mode
    // passif, aucune recherche n'est lancée : le routeur n'ouvre donc pas de
    // lien sortant.
    let advertised_names = if options.passive {
        None
    } else {
        match media_bus.find_advertised_name(MEDIA_PLAYER_SERVICE).await {
            Ok((reply, receiver)) => {
                tracer.info(&format!("recherche des noms média activée ({reply:?})"));
                Some(receiver)
            }
            Err(error) => {
                tracer.info(&format!(
                    "recherche des noms média impossible : {error} (résolution des meneurs limitée)"
                ));
                None
            }
        }
    };
    let _advertised_names = advertised_names;

    // L'annonce est émise après l'enregistrement de l'intérêt About
    // (`WhoImplements`) : le routeur ne conserve un signal sessionless que
    // s'il correspond déjà à une règle locale. Émise trop tôt, l'annonce
    // n'est jamais rejouée aux clients qui se connectent plus tard.
    if let Err(error) = about::announce(
        &media_bus,
        &options,
        &media_objects,
        MEDIA_PLAYER_PORT,
        MEDIA_APP_NAME,
    )
    .await
    {
        tracer.info(&format!("annonce About média impossible : {error}"));
    } else {
        tracer.info("annonce About média émise (DeviceId inclus)");
    }
    if let (Some(bus), true) = (&system_bus, system_sessions.is_some()) {
        if let Err(error) = about::announce(
            bus,
            &options,
            &system_objects,
            MCU_SYSTEM_PORT,
            SYSTEM_APP_NAME,
        )
        .await
        {
            tracer.info(&format!("annonce About système impossible : {error}"));
        } else {
            tracer.info("annonce About système émise (DeviceId inclus)");
        }
    }

    let mut lead_session: Option<(String, u32)> = None;
    // Sessions ouvertes vers les esclaves de la zone locale, utilisées pour
    // adresser les signaux de meneur (`SlaveState`) comme un vrai lecteur.
    let mut local_slave_sessions: HashMap<String, u32> = HashMap::new();
    if let Some(lead) = options.join.clone() {
        let bus_task = Arc::clone(&media_bus);
        let device_task = device.clone();
        let tracer_task = tracer.clone();
        let our_name = our_slave_name.clone();
        let outcome_tx = outcome_tx.clone();
        tracer.info(&format!(
            "jonction initiale à {lead} lancée en tâche de fond"
        ));
        tokio::spawn(async move {
            match join_zone(
                &bus_task,
                &device_task,
                &tracer_task,
                &lead,
                &our_name,
                &our_name,
            )
            .await
            {
                Ok(session) => {
                    let _ = outcome_tx.send(BackgroundOutcome::Joined { lead, session });
                }
                Err(error) => {
                    let _ = outcome_tx.send(BackgroundOutcome::JoinFailed {
                        lead,
                        error: error.to_string(),
                    });
                }
            }
        });
    }

    print_banner(&media_name, &system_name, &options);

    let stdin = tokio::io::stdin();
    let mut lines = BufReader::new(stdin).lines();
    let mut console_open = true;
    let ctrl_c = tokio::signal::ctrl_c();
    tokio::pin!(ctrl_c);
    let mut media_incoming = media_bus.subscribe();
    let mut system_incoming = system_bus.as_ref().map(|bus| bus.subscribe());

    loop {
        tokio::select! {
            message = media_incoming.recv() => {
                match message {
                    Ok(message) => {
                        tracer.incoming(&message);
                        if message.message_type == MessageType::MethodCall
                            && !is_accept_session(&message)
                        {
                            let interface = field_str(&message, HEADER_FIELD_INTERFACE)
                                .map(str::to_owned);
                            let sender = field_str(&message, HEADER_FIELD_SENDER)
                                .map(str::to_owned);
                            let resolved = if interface.as_deref()
                                == Some(ZONE_MANAGER_INTERFACE)
                            {
                                resolve_media_name(&media_bus, sender.as_deref(), &tracer).await
                            } else {
                                None
                            };
                            device.set_current_sender(sender, resolved);

                            if !media.dispatch_alljoyn(&media_bus, &message).await? {
                                media_bus.reply_with_error(
                                    &message,
                                    DBUS_ERROR_UNKNOWN_OBJECT,
                                    "objet ou interface non exposé par l'endpoint média",
                                )
                                .await?;
                            }
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(count)) => {
                        tracer.lagged(count);
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
            message = recv_optional_message(system_incoming.as_mut()) => {
                match message {
                    Ok(message) => {
                        tracer.incoming(&message);
                        if message.message_type == MessageType::MethodCall
                            && !is_accept_session(&message)
                        {
                            let bus = system_bus
                                .as_ref()
                                .expect("récepteur système associé au bus système");
                            if !system.dispatch_alljoyn(bus, &message).await? {
                                bus.reply_with_error(
                                    &message,
                                    DBUS_ERROR_UNKNOWN_OBJECT,
                                    "objet ou interface non exposé par l'endpoint système",
                                )
                                .await?;
                            }
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(count)) => {
                        tracer.lagged(count);
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => {}
                }
            }
            event = media_sessions.recv() => {
                handle_session_event(event?, &media_bus, &tracer, "média").await?;
            }
            event = recv_optional_session(system_sessions.as_mut()) => {
                let bus = system_bus
                    .as_ref()
                    .expect("session système associée au bus système");
                handle_session_event(event?, bus, &tracer, "système").await?;
            }
            event = recv_optional_session(extra_two.as_mut()) => {
                handle_session_event(event?, &media_bus, &tracer, "média (port 2)").await?;
            }
            event = recv_optional_session(extra_three.as_mut()) => {
                handle_session_event(event?, &media_bus, &tracer, "média (port 3)").await?;
            }
            Some(event) = event_rx.recv() => {
                handle_device_event(event, &media_bus, &media, &tracer, &options, &outcome_tx).await?;
            }
            Some(outcome) = outcome_rx.recv() => {
                handle_background_outcome(
                    outcome,
                    &media_bus,
                    &media,
                    &tracer,
                    &mut lead_session,
                    &mut local_slave_sessions,
                )
                .await?;
            }
            line = lines.next_line(), if console_open => {
                match line {
                    Ok(Some(line)) => {
                        if !handle_command(
                            &line,
                            &media_bus,
                            &media,
                            &tracer,
                            &media_name,
                            &options,
                            &mut lead_session,
                            &mut local_slave_sessions,
                            &outcome_tx,
                        )
                        .await?
                        {
                            break;
                        }
                    }
                    Ok(None) => {
                        console_open = false;
                        tracer.info("entrée standard fermée : console désactivée");
                    }
                    Err(error) => {
                        console_open = false;
                        tracer.info(&format!(
                            "lecture de l'entrée standard impossible : {error} ; console désactivée"
                        ));
                    }
                }
            }
            _ = &mut ctrl_c => {
                tracer.info("interruption demandée, arrêt");
                break;
            }
        }
    }

    media_bus.disconnect().await;
    if let Some(bus) = &system_bus {
        bus.disconnect().await;
    }
    Ok(())
}

fn print_banner(media_name: &str, system_name: &str, options: &Options) {
    println!();
    println!("Lecteur AllPlay factice");
    println!("  nom affiché      : {}", options.display_name);
    println!("  deviceId         : {}", options.device_id);
    println!("  service média    : {media_name}");
    if options.system_endpoint {
        println!("  service système  : {system_name}");
    }
    if !options.capture_ports.is_empty() {
        println!("  ports annexes    : {:?}", options.capture_ports);
    }
    println!("  zone initiale    : {}", options.zone_id);
    println!();
    println!("Tapez « help » pour la liste des commandes.");
    println!();
}

/// Installe les filtres de signaux de zone.
///
/// Les signaux émis dans une session sont relayés aux membres de cette
/// session. Les filtres restent utiles pour les signaux hors session.
async fn subscribe_zone_signals(bus: &BusAttachment, tracer: &Tracer) {
    for member in [
        "EnabledChanged",
        "OnZoneChanged",
        "PlayerReady",
        "SlaveOutOfData",
        "SlaveState",
    ] {
        match bus
            .subscribe_signal(
                None,
                MEDIA_PLAYER_PATH,
                ZONE_MANAGER_INTERFACE,
                member,
                None,
            )
            .await
        {
            Ok(_receiver) => {
                // Le récepteur n'est pas lu : la trace passe par `bus.subscribe()`.
                // Le filtre reste installé sur le bus jusqu'à la déconnexion.
            }
            Err(error) => tracer.info(&format!(
                "filtre de signal {ZONE_MANAGER_INTERFACE}.{member} non installé : {error}"
            )),
        }
    }
}

/// Établit un lien de session `ALL_NAMES` vers un meneur.
///
/// Le transfert de noms `ALL_NAMES` (`SessionOpts::ALL_NAMES`, valeur 0)
/// demande au routeur du meneur d'importer nos noms bien connus. C'est ce lien
/// qui rend notre lecteur appelable depuis le bus du meneur : sans lui, le
/// meneur joint notre session puis la détache sans envoyer `SetZoneLead`.
async fn link_names(bus: &BusAttachment, tracer: &Tracer, leader: &str) -> Option<u32> {
    let options = SessionOptions {
        name_transfer: 0,
        ..SessionOptions::default()
    };
    for attempt in 1..=20 {
        match bus
            .join_session_with_options(leader, MEDIA_PLAYER_PORT, options)
            .await
        {
            Ok(session) => {
                tracer.info(&format!(
                    "session ALL_NAMES {session} ouverte vers {leader}"
                ));
                return Some(session);
            }
            Err(error) => {
                tracer.info(&format!(
                    "lien ALL_NAMES vers {leader} indisponible (tentative {attempt}/20) : {error}"
                ));
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        }
    }
    None
}

/// Rejoint la zone d'un meneur en appelant `CreateZone` sur celui-ci.
///
/// Le nom de service bien connu du routeur est résolu directement par
/// `JoinSession`. Le meneur reçoit la liste des esclaves contenant ce lecteur,
/// puis c'est lui qui pilote la suite du protocole.
async fn join_zone(
    bus: &BusAttachment,
    device: &Device,
    tracer: &Tracer,
    lead: &str,
    our_name: &str,
    slave_name: &str,
) -> Result<u32, Box<dyn Error>> {
    tracer.info(&format!("session vers le meneur {lead}"));
    // Au démarrage, le nom du meneur relayé par le routeur n'est pas encore
    // importé : `JoinSession` répond alors `UNJOINABLE_SESSION` (disposition 4).
    // On retente pendant une dizaine de secondes avant de conclure à un échec.
    let mut last_error = None;
    let mut joined = None;
    for attempt in 1..=20 {
        match bus.join_session(lead, MEDIA_PLAYER_PORT).await {
            Ok(session) => {
                joined = Some(session);
                break;
            }
            Err(error) => {
                tracer.info(&format!(
                    "session vers {lead} indisponible (tentative {attempt}/20) : {error}"
                ));
                last_error = Some(error);
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        }
    }
    let session = match joined {
        Some(session) => session,
        None => {
            return Err(last_error
                .expect("au moins une tentative de JoinSession")
                .into())
        }
    };
    tracer.info(&format!("session {session} ouverte vers {lead}"));
    let destination = routing_destination(bus, lead, tracer).await;

    // Poignée de main : sur un lecteur réel, `CreateZone` envoyé juste après
    // `JoinSession` peut rester sans réponse, alors qu'un premier
    // `GetPlayerInfo` sur la même session aboutit. Cet appel confirme que
    // l'hôte a bien enregistré la session avant l'appel de zone.
    let handshake = MediaPlayerClient::for_service(bus, destination.clone())
        .with_session_id(session)
        .get_player_info()
        .await;
    let initial_zone = match handshake {
        Ok((name, _, _, zone)) => {
            tracer.info(&format!(
                "poignée de main avec {name} : zone={} timestamp={}",
                zone.zone_id, zone.timestamp
            ));
            zone.zone_id
        }
        Err(error) => {
            tracer.info(&format!("poignée de main impossible : {error}"));
            let _ = bus.leave_session(session).await;
            return Err(error.into());
        }
    };

    // Un lecteur réel met une dizaine de secondes à traiter une création de
    // zone non vide, puis coupe brièvement sa connexion au routeur : la réponse
    // AllJoyn est perdue. On attend son retour et on vérifie l'identifiant de
    // zone avant de retenter.
    let zone_client =
        ZoneManagerClient::for_service(bus, destination.clone()).with_session_id(session);
    let mut last_error = None;
    for attempt in 1..=2 {
        tracer.outgoing_call(
            &destination,
            ZONE_MANAGER_INTERFACE,
            "CreateZone",
            "as",
            &format!("{slave_name:?}"),
        );

        match zone_client.create_zone(vec![slave_name.to_owned()]).await {
            Ok((zone_id, timestamp, slaves)) => {
                tracer.info(&format!(
                    "CreateZone sur {lead} -> zone={zone_id}, timestamp={timestamp}, esclaves={slaves:?} (tentative {attempt})"
                ));
                if slave_name == our_name {
                    let own_timestamp = slaves.get(our_name).copied().unwrap_or(timestamp);
                    let lead_id = lead_device_id(lead);
                    device.begin_remote_zone(zone_id, lead_id, own_timestamp);
                }
                return Ok(session);
            }
            Err(error) => {
                tracer.info(&format!(
                    "CreateZone tentative {attempt}/2 échouée : {error}"
                ));
                last_error = Some(error);

                if let Some(new_session) = wait_for_new_zone(
                    bus,
                    tracer,
                    lead,
                    &initial_zone,
                    device,
                    our_name,
                    slave_name,
                )
                .await
                {
                    let _ = bus.leave_session(session).await;
                    return Ok(new_session);
                }
            }
        }
    }

    let _ = bus.leave_session(session).await;
    Err(last_error
        .expect("au moins une tentative de CreateZone")
        .into())
}

/// Attend le retour d'un meneur après une création de zone et vérifie que son
/// identifiant de zone a changé.
///
/// Sur les lecteurs observés, `CreateZone` avec une liste d'esclaves non vide
/// prend une dizaine de secondes, puis le lecteur disparaît quelques secondes
/// du routeur avant de revenir avec une nouvelle zone. La réponse AllJoyn est
/// alors perdue ; cette vérification permet de constater la création malgré
/// tout. Une nouvelle session est ouverte et renvoyée si la zone a changé.
async fn wait_for_new_zone(
    bus: &BusAttachment,
    tracer: &Tracer,
    lead: &str,
    initial_zone: &str,
    device: &Device,
    our_name: &str,
    slave_name: &str,
) -> Option<u32> {
    for attempt in 0..30 {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let Some(destination) = owner_of(bus, lead).await else {
            continue;
        };
        let Ok(session) = bus.join_session(lead, MEDIA_PLAYER_PORT).await else {
            continue;
        };
        let info = MediaPlayerClient::for_service(bus, destination)
            .with_session_id(session)
            .get_player_info()
            .await;
        match info {
            Ok((_, _, _, zone)) if zone.zone_id != initial_zone => {
                tracer.info(&format!(
                    "le meneur {lead} est revenu avec la zone {} (timestamp {}) après {:.1}s",
                    zone.zone_id,
                    zone.timestamp,
                    f64::from(attempt + 1) * 0.5
                ));
                if slave_name == our_name {
                    device.begin_remote_zone(zone.zone_id, lead_device_id(lead), 0);
                }
                return Some(session);
            }
            Ok(_) | Err(_) => {
                let _ = bus.leave_session(session).await;
            }
        }
    }
    None
}

/// Contacte un esclave avec `SetZoneLead` et renvoie sa session et son
/// horodatage.
///
/// La session ouverte vers l'esclave est volontairement conservée : le meneur
/// peut s'en servir pour les signaux de zone destinés à ses membres.
async fn probe_slave(
    bus: &BusAttachment,
    tracer: &Tracer,
    slave: &str,
    zone_id: &str,
    options: &Options,
) -> Result<(u32, i32), Box<dyn Error>> {
    let session = bus.join_session(slave, MEDIA_PLAYER_PORT).await?;
    tracer.info(&format!("session {session} ouverte vers l'esclave {slave}"));
    let destination = routing_destination(bus, slave, tracer).await;
    tracer.outgoing_call(
        &destination,
        ZONE_MANAGER_INTERFACE,
        "SetZoneLead",
        "squ",
        &format!(
            "[{zone_id:?}, {:?}, {}]",
            options.time_server_ip, options.time_server_port
        ),
    );

    let result = ZoneManagerClient::for_service(bus, destination)
        .with_session_id(session)
        .set_zone_lead(
            zone_id.to_owned(),
            options.time_server_ip.clone(),
            options.time_server_port,
        )
        .await;

    match result {
        Ok(timestamp) => {
            tracer.info(&format!("SetZoneLead sur {slave} -> timestamp {timestamp}"));
            Ok((session, timestamp))
        }
        Err(error) => {
            let _ = bus.leave_session(session).await;
            Err(error.into())
        }
    }
}

async fn handle_device_event(
    event: DeviceEvent,
    bus: &Arc<BusAttachment>,
    media: &MediaPlayerService<Device>,
    tracer: &Tracer,
    options: &Options,
    outcome_tx: &mpsc::UnboundedSender<BackgroundOutcome>,
) -> Result<(), Box<dyn Error>> {
    match event {
        DeviceEvent::ZoneCreated {
            zone_id,
            timestamp,
            slaves,
        } => {
            tracer.info(&format!(
                "zone locale {zone_id} créée à {timestamp} avec {} esclave(s) ; envoi de SetZoneLead",
                slaves.len()
            ));
            if slaves.is_empty() {
                let snapshot = media.handler().zone_snapshot();
                emit_zone_changed(bus, media, tracer, &snapshot).await?;
                return Ok(());
            }

            // Les `SetZoneLead` sont menés en tâche de fond : un esclave réel
            // peut ouvrir une session vers ce lecteur avant de répondre.
            let bus = Arc::clone(bus);
            let tracer = tracer.clone();
            let options = options.clone();
            let outcome_tx = outcome_tx.clone();
            tokio::spawn(async move {
                let mut timestamps = HashMap::new();
                let mut sessions = HashMap::new();
                for slave in slaves.keys() {
                    match probe_slave(&bus, &tracer, slave, &zone_id, &options).await {
                        Ok((session, stamp)) => {
                            timestamps.insert(slave.clone(), stamp);
                            sessions.insert(slave.clone(), session);
                        }
                        Err(error) => {
                            tracer.info(&format!("SetZoneLead vers {slave} impossible : {error}"));
                        }
                    }
                }
                let _ = outcome_tx.send(BackgroundOutcome::SlavesProbed {
                    timestamps,
                    sessions,
                });
            });
        }
    }
    Ok(())
}

/// Traite le résultat d'une opération menée en tâche de fond.
async fn handle_background_outcome(
    outcome: BackgroundOutcome,
    bus: &Arc<BusAttachment>,
    media: &MediaPlayerService<Device>,
    tracer: &Tracer,
    lead_session: &mut Option<(String, u32)>,
    local_slave_sessions: &mut HashMap<String, u32>,
) -> Result<(), Box<dyn Error>> {
    match outcome {
        BackgroundOutcome::Joined { lead, session } => {
            tracer.info(&format!("jonction à {lead} réussie (session {session})"));
            if let Some((_, previous)) = lead_session.replace((lead, session)) {
                let _ = bus.leave_session(previous).await;
            }
        }
        BackgroundOutcome::JoinFailed { lead, error } => {
            tracer.info(&format!("jonction à {lead} impossible : {error}"));
        }
        BackgroundOutcome::SlavesProbed {
            timestamps,
            sessions,
        } => {
            media.handler().update_slave_timestamps(&timestamps);
            local_slave_sessions.clear();
            local_slave_sessions.extend(sessions);
            let snapshot = media.handler().zone_snapshot();
            emit_zone_changed(bus, media, tracer, &snapshot).await?;
        }
        BackgroundOutcome::Released { lead, error } => match error {
            Some(error) => tracer.info(&format!(
                "libération de la zone distante {lead} impossible : {error}"
            )),
            None => tracer.info(&format!("zone distante {lead} libérée")),
        },
    }
    Ok(())
}

async fn emit_zone_changed(
    bus: &BusAttachment,
    media: &MediaPlayerService<Device>,
    tracer: &Tracer,
    snapshot: &ZoneSnapshot,
) -> Result<(), BusError> {
    tracer.outgoing_signal(
        "*",
        ZONE_MANAGER_INTERFACE,
        "OnZoneChanged",
        "sia{si}",
        &format!(
            "[{:?}, {}, {:?}]",
            snapshot.zone_id, snapshot.timestamp, snapshot.slaves
        ),
    );
    media
        .media_player()
        .emit_zone_manager_on_zone_changed(
            bus,
            snapshot.zone_id.clone(),
            snapshot.timestamp,
            snapshot.slaves.clone(),
        )
        .await
}

async fn handle_session_event(
    event: SessionPortEvent,
    bus: &BusAttachment,
    tracer: &Tracer,
    endpoint: &str,
) -> Result<(), BusError> {
    match event {
        SessionPortEvent::JoinRequested(request) => {
            tracer.info(&format!(
                "[{endpoint}] demande de session {} de {} sur le port {} : acceptée",
                request.session_id, request.joiner, request.session_port
            ));
            request.respond(bus, true).await?;
        }
        SessionPortEvent::Joined {
            session_port,
            session_id,
            joiner,
        } => {
            tracer.info(&format!(
                "[{endpoint}] session {session_id} (port {session_port}) rejointe par {joiner}"
            ));
        }
        SessionPortEvent::Lost {
            session_id,
            reason,
            disposition,
        } => {
            tracer.info(&format!(
                "[{endpoint}] session {session_id} perdue (raison={reason:?}, disposition={disposition:?})"
            ));
        }
    }
    Ok(())
}

/// Reçoit un événement de session, ou attend indéfiniment si l'endpoint est
/// désactivé.
async fn recv_optional_session(
    receiver: Option<&mut SessionPortReceiver<'_>>,
) -> Result<SessionPortEvent, BusError> {
    match receiver {
        Some(receiver) => receiver.recv().await,
        None => std::future::pending().await,
    }
}

/// Reçoit un message du bus système, ou attend indéfiniment si l'endpoint
/// système est désactivé.
async fn recv_optional_message(
    receiver: Option<&mut tokio::sync::broadcast::Receiver<Message>>,
) -> Result<Message, tokio::sync::broadcast::error::RecvError> {
    match receiver {
        Some(receiver) => receiver.recv().await,
        None => std::future::pending().await,
    }
}

/// Traite une ligne de la console. Renvoie `false` pour quitter.
#[allow(clippy::too_many_arguments)]
async fn handle_command(
    line: &str,
    bus: &Arc<BusAttachment>,
    media: &MediaPlayerService<Device>,
    tracer: &Tracer,
    media_name: &str,
    options: &Options,
    lead_session: &mut Option<(String, u32)>,
    local_slave_sessions: &mut HashMap<String, u32>,
    outcome_tx: &mpsc::UnboundedSender<BackgroundOutcome>,
) -> Result<bool, Box<dyn Error>> {
    let mut parts = line.split_whitespace();
    match parts.next() {
        None => {}
        Some("help") => print_commands(),
        Some("state") => print_state(media, options),
        Some("join") => {
            let lead = parts
                .next()
                .ok_or_else(|| "join : nom du meneur manquant".to_owned())
                .map_err(|error| -> Box<dyn Error> { error.into() })?;
            let lead = expand_name(lead, media_name);
            let our_slave = options.media_service_base();
            let slave = parts
                .next()
                .map(|name| match name {
                    "demo" | "self" => our_slave.clone(),
                    other => expand_name(other, media_name),
                })
                .unwrap_or_else(|| our_slave.clone());
            let bus_task = Arc::clone(bus);
            let device = media.handler().clone();
            let tracer_task = tracer.clone();
            let our_name = our_slave;
            let outcome_tx = outcome_tx.clone();
            tracer.info(&format!(
                "jonction à {lead} lancée en tâche de fond (esclave annoncé : {slave})"
            ));
            tokio::spawn(async move {
                match join_zone(&bus_task, &device, &tracer_task, &lead, &our_name, &slave).await {
                    Ok(session) => {
                        let _ = outcome_tx.send(BackgroundOutcome::Joined { lead, session });
                    }
                    Err(error) => {
                        let _ = outcome_tx.send(BackgroundOutcome::JoinFailed {
                            lead,
                            error: error.to_string(),
                        });
                    }
                }
            });
        }
        Some("create") => {
            let slaves = parts
                .flat_map(|part| part.split(','))
                .filter(|name| !name.is_empty())
                .map(|name| expand_name(name, media_name))
                .collect::<Vec<_>>();
            let result = ZoneManagerHandler::create_zone(media.handler(), slaves).await?;
            local_slave_sessions.clear();
            tracer.info(&format!(
                "zone locale créée : zone={}, timestamp={}, esclaves={:?}",
                result.0, result.1, result.2
            ));
        }
        Some("release") => {
            if let Some((lead, session)) = lead_session.take() {
                tracer.outgoing_call(
                    lead.as_str(),
                    ZONE_MANAGER_INTERFACE,
                    "CreateZone",
                    "as",
                    "[]",
                );
                let bus_task = Arc::clone(bus);
                let tracer_task = tracer.clone();
                let outcome_tx = outcome_tx.clone();
                tokio::spawn(async move {
                    let destination = routing_destination(&bus_task, &lead, &tracer_task).await;
                    let error = match ZoneManagerClient::for_service(&bus_task, destination)
                        .with_session_id(session)
                        .create_zone(Vec::new())
                        .await
                    {
                        Ok(reply) => {
                            tracer_task
                                .info(&format!("CreateZone de libération sur {lead} -> {reply:?}"));
                            None
                        }
                        Err(error) => Some(error.to_string()),
                    };
                    let _ = bus_task.leave_session(session).await;
                    let _ = outcome_tx.send(BackgroundOutcome::Released { lead, error });
                });
            }
            media.handler().reset_zone(short_token(16));
            let snapshot = media.handler().zone_snapshot();
            local_slave_sessions.clear();
            emit_zone_changed(bus, media, tracer, &snapshot).await?;
        }
        Some("signal") => match parts.next() {
            Some("slave-state") => {
                let Some(state) = parts.next() else {
                    tracer.info(
                        "usage : signal slave-state <état> <url> [timestamp] [startTime] [currentPosition] [nextStream]",
                    );
                    return Ok(true);
                };
                let Some(url) = parts.next() else {
                    tracer.info(
                        "usage : signal slave-state <état> <url> [timestamp] [startTime] [currentPosition] [nextStream]",
                    );
                    return Ok(true);
                };
                let timestamp = match parts.next() {
                    Some(value) => value.parse::<i32>().map_err(|error| {
                        format!("timestamp SlaveState invalide : {value} ({error})")
                    })?,
                    None => unix_ms_i32(),
                };
                let start_time = match parts.next() {
                    Some(value) => value.parse::<u64>().map_err(|error| {
                        format!("startTime SlaveState invalide : {value} ({error})")
                    })?,
                    None => 0,
                };
                let current_position = match parts.next() {
                    Some(value) => value.parse::<u64>().map_err(|error| {
                        format!("currentPosition SlaveState invalide : {value} ({error})")
                    })?,
                    None => 0,
                };
                let next_stream = parts.next().unwrap_or("").to_owned();

                if local_slave_sessions.is_empty() {
                    tracer.info(
                        "signal slave-state ignoré : aucune session ouverte vers un esclave local",
                    );
                } else {
                    for (slave, session) in local_slave_sessions.iter() {
                        let body = format!(
                            "[{timestamp}, {state:?}, {url:?}, {start_time}, {current_position}, {next_stream:?}]"
                        );
                        tracer.outgoing_signal(
                            &format!("{slave} (session {session})"),
                            ZONE_MANAGER_INTERFACE,
                            "SlaveState",
                            "isstts",
                            &body,
                        );
                        bus.emit_signal(
                            MEDIA_PLAYER_PATH,
                            ZONE_MANAGER_INTERFACE,
                            "SlaveState",
                            "isstts",
                            &[
                                Value::Int32(timestamp),
                                Value::String(state.to_owned()),
                                Value::String(url.to_owned()),
                                Value::UInt64(start_time),
                                Value::UInt64(current_position),
                                Value::String(next_stream.clone()),
                            ],
                            Some(*session),
                        )
                        .await?;
                    }
                }
            }
            Some("ready") => {
                let latency = parts
                    .next()
                    .and_then(|value| value.parse::<u64>().ok())
                    .unwrap_or(0);
                tracer.outgoing_signal(
                    "*",
                    ZONE_MANAGER_INTERFACE,
                    "PlayerReady",
                    "t",
                    &format!("[{latency}]"),
                );
                media
                    .media_player()
                    .emit_zone_manager_player_ready(bus, latency)
                    .await?;
            }
            Some("out-of-data") => {
                tracer.outgoing_signal("*", ZONE_MANAGER_INTERFACE, "SlaveOutOfData", "", "[]");
                media
                    .media_player()
                    .emit_zone_manager_slave_out_of_data(bus)
                    .await?;
            }
            other => tracer.info(&format!(
                "signal inconnu : {} (attendu : slave-state, ready [latence] ou out-of-data)",
                other.unwrap_or("-")
            )),
        },
        Some("mode") => match parts.next() {
            Some("slave") => {
                media.handler().set_zone_lead_mode(SetZoneLeadMode::Slave);
                tracer.info("SetZoneLead interprété comme « ce lecteur devient esclave »");
            }
            Some("lead") => {
                media.handler().set_zone_lead_mode(SetZoneLeadMode::Lead);
                tracer.info("SetZoneLead interprété comme « ce lecteur devient meneur »");
            }
            _ => tracer.info("usage : mode slave|lead"),
        },
        Some("quit") | Some("exit") => return Ok(false),
        Some(other) => tracer.info(&format!("commande inconnue : {other} (tapez « help »)")),
    }
    Ok(true)
}

fn print_commands() {
    println!("Commandes :");
    println!("  state                      Affiche l'état de zone local");
    println!(
        "  join <MENEUR> [ESCLAVE]     Appelle CreateZone sur un meneur (ce lecteur = esclave par défaut)"
    );
    println!("  create <ESCLAVE,...>        Crée une zone locale et envoie SetZoneLead");
    println!("  release                    Libère la zone locale ou distante");
    println!(
        "  signal slave-state <état> <url> [timestamp] [startTime] [currentPosition] [nextStream]"
    );
    println!("                             Envoie SlaveState aux esclaves de la zone locale");
    println!("  signal ready [LATENCE]     Émet PlayerReady");
    println!("  signal out-of-data         Émet SlaveOutOfData");
    println!("  mode slave|lead            Change l'interprétation de SetZoneLead");
    println!("  quit                       Quitte");
}

fn print_state(media: &MediaPlayerService<Device>, options: &Options) {
    let snapshot = media.handler().zone_snapshot();
    println!("État local :");
    println!("  nom        : {}", media.handler().display_name());
    println!("  service    : {}", media.handler().service_name());
    println!("  deviceId   : {}", media.handler().device_id());
    println!("  zone       : {}", snapshot.zone_id);
    println!("  timestamp  : {}", snapshot.timestamp);
    println!("  rôle       : {:?}", snapshot.role);
    println!("  esclaves   : {:?}", snapshot.slaves);
    println!("  SetZoneLead: {:?}", media.handler().zone_lead_mode());
    println!(
        "  temps      : {}:{}",
        options.time_server_ip, options.time_server_port
    );
}

/// Horodatage courant en millisecondes depuis l'époque Unix, tronqué en `i32`
/// comme les champs AllPlay.
fn unix_ms_i32() -> i32 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i32)
        .unwrap_or(0)
}

/// Remplace les alias `demo` et `self` par le nom complet du serveur.
fn expand_name(name: &str, media_name: &str) -> String {
    if name == "demo" || name == "self" {
        media_name.to_owned()
    } else {
        name.to_owned()
    }
}

fn field_str(message: &Message, code: u8) -> Option<&str> {
    match message.field(code) {
        Some(HeaderField::Path(value))
        | Some(HeaderField::Interface(value))
        | Some(HeaderField::Member(value))
        | Some(HeaderField::ErrorName(value))
        | Some(HeaderField::Destination(value))
        | Some(HeaderField::Sender(value))
        | Some(HeaderField::Signature(value)) => Some(value),
        _ => None,
    }
}

fn is_accept_session(message: &Message) -> bool {
    message.message_type == MessageType::MethodCall
        && matches!(
            message.field(HEADER_FIELD_PATH),
            Some(HeaderField::Path(path)) if path == ALLJOYN_BUS_PEER_PATH
        )
        && matches!(
            message.field(HEADER_FIELD_INTERFACE),
            Some(HeaderField::Interface(interface)) if interface == ALLJOYN_BUS_SESSION_SERVICE
        )
        && matches!(
            message.field(HEADER_FIELD_MEMBER),
            Some(HeaderField::Member(member)) if member == ACCEPT_SESSION_MEMBER
        )
}

/// Résout un nom de service bien connu vers le nom unique utilisé comme
/// destination des appels de méthode.
///
/// Le routeur de référence relaie les annonces de ses pairs mais ne route pas
/// un appel adressé à leur nom bien connu : le champ `destination` doit porter
/// le nom unique du propriétaire. Ce nom unique s'obtient auprès du routeur
/// local ou du routeur qui a relayé le lecteur (`:GUID.1`).
///
/// Le routeur local n'importe les noms de ses pairs qu'après une recherche
/// `FindAdvertisedName` ; la résolution est donc retentée quelques instants.
/// L'échec n'est pas fatal : le nom bien connu est alors conservé, ce qui
/// convient aux routeurs qui le routent directement.
async fn routing_destination(bus: &BusAttachment, name: &str, tracer: &Tracer) -> String {
    for attempt in 0..8 {
        match owner_of(bus, name).await {
            Some(owner) => {
                tracer.info(&format!("{name} est détenu par {owner}"));
                return owner;
            }
            None => tokio::time::sleep(Duration::from_millis(250 * (attempt + 1))).await,
        }
    }
    tracer.info(&format!(
        "propriétaire de {name} introuvable ; nom bien connu conservé"
    ));
    name.to_owned()
}

/// Cherche le nom unique propriétaire d'un nom bien connu.
async fn owner_of(bus: &BusAttachment, name: &str) -> Option<String> {
    for destination in dbus_destinations(bus).await {
        if let Ok(Some(owner)) = name_owner_at(bus, &destination, name).await {
            return Some(owner);
        }
    }
    None
}

/// Liste les destinations à interroger pour les services de noms : le démon
/// D-Bus local puis les démons des routeurs relayés (`:GUID.1`).
async fn dbus_destinations(bus: &BusAttachment) -> Vec<String> {
    let mut destinations = vec![DBUS_SERVICE.to_owned()];
    if let Ok(names) = list_names_at(bus, DBUS_SERVICE).await {
        for name in names {
            if name.starts_with(':') && name.ends_with(".1") && name != DBUS_SERVICE {
                destinations.push(name);
            }
        }
    }
    destinations
}

/// Résout le nom unique d'un appelant vers son nom de service média.
///
/// Le routeur renseigne toujours le champ `sender` avec le nom unique du
/// client. Pour que `GetPlayerInfo` puisse annoncer un meneur sous son nom de
/// service, on parcourt les noms connus du routeur local et des routeurs
/// relayés. L'échec de résolution n'est pas fatal : le nom unique est alors
/// conservé.
async fn resolve_media_name(
    bus: &BusAttachment,
    owner: Option<&str>,
    tracer: &Tracer,
) -> Option<String> {
    let owner = owner?;

    for destination in dbus_destinations(bus).await {
        let names = match list_names_at(bus, &destination).await {
            Ok(names) => names,
            Err(error) => {
                tracer.info(&format!(
                    "résolution de {owner} impossible (ListNames auprès de {destination}) : {error}"
                ));
                continue;
            }
        };

        for name in names {
            if !name.starts_with(PLAYER_NAME_PREFIX) || name == MEDIA_PLAYER_SERVICE {
                continue;
            }
            match name_owner_at(bus, &destination, &name).await {
                Ok(Some(name_owner)) if name_owner == owner => return Some(name),
                Ok(_) => {}
                Err(error) => tracer.info(&format!(
                    "résolution de {owner} impossible (GetNameOwner {name} auprès de {destination}) : {error}"
                )),
            }
        }
    }
    None
}

async fn list_names_at(bus: &BusAttachment, destination: &str) -> Result<Vec<String>, BusError> {
    let values = bus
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

async fn name_owner_at(
    bus: &BusAttachment,
    destination: &str,
    name: &str,
) -> Result<Option<String>, BusError> {
    let values = bus
        .proxy_object(destination, DBUS_PATH)
        .call_method_with_timeout(
            DBUS_INTERFACE,
            "GetNameOwner",
            "s",
            &[Value::String(name.to_owned())],
            NAME_QUERY_TIMEOUT,
        )
        .await;

    match values {
        Ok(values) => match values.as_slice() {
            [Value::String(owner)] => Ok(Some(owner.clone())),
            _ => Ok(None),
        },
        Err(BusError::RemoteError(_) | BusError::Timeout) => Ok(None),
        Err(error) => Err(error),
    }
}
