// SPDX-License-Identifier: BSL-1.0
//! Analyse des arguments de la ligne de commande.

use uuid::Uuid;

/// Interprétation retenue pour `net.allplay.ZoneManager.SetZoneLead`.
///
/// La sémantique de cette méthode n'est pas documentée publiquement. Deux
/// lectures sont plausibles :
///
/// * `slave` : le meneur de zone appelle `SetZoneLead` sur chaque esclave pour
///   lui indiquer la zone et le serveur de temps à utiliser ;
/// * `lead` : un contrôleur appelle `SetZoneLead` sur le lecteur choisi pour en
///   faire le meneur de la zone.
///
/// Le mode par défaut est `slave`, qui correspond aux paramètres observés
/// (`timeServerIp` / `timeServerPort`) et à l'usage de `CreateZone` sur le
/// meneur. Il peut être changé à l'exécution avec la commande `mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetZoneLeadMode {
    /// Le lecteur qui reçoit l'appel devient esclave.
    Slave,
    /// Le lecteur qui reçoit l'appel devient meneur.
    Lead,
}

/// Options du serveur factice.
#[derive(Debug, Clone)]
pub struct Options {
    /// Adresse du routeur AllJoyn.
    pub router: String,
    /// Nom affiché renvoyé par `GetPlayerInfo`.
    pub display_name: String,
    /// Identifiant de device, stable pour un lecteur donné.
    pub device_id: String,
    /// Suffixe d'instance du nom de service, non stable.
    pub instance: String,
    /// Identifiant de zone initial.
    pub zone_id: String,
    /// Ports de session de l'endpoint média, dans l'ordre.
    ///
    /// Le premier port est celui de l'enregistrement et de l'annonce `About` ;
    /// les suivants sont liés sur le même bus et exposent les mêmes objets.
    pub media_ports: Vec<u16>,
    /// Enregistre aussi l'endpoint système (port de session 1000).
    pub system_endpoint: bool,
    /// Ports annexes écoutés pour observer les protocoles hors AllJoyn.
    pub capture_ports: Vec<u16>,
    /// Mode passif : aucune recherche de noms ni abonnement aux signaux.
    ///
    /// Un routeur ouvre un lien sortant vers chaque pair découvert dès qu'un
    /// client local détient une recherche ou une règle de correspondance. Le
    /// mode passif évite ce lien sortant et laisse le pair distant nous
    /// joindre, ce qui est nécessaire quand le routeur local n'est joignable
    /// que dans un sens.
    pub passive: bool,
    /// Nom du meneur de zone à rejoindre au démarrage.
    pub join: Option<String>,
    /// Identifiant d'application annoncé dans `About`, stable pour une
    /// exécution.
    pub app_id: Uuid,
    /// Meneur dont il faut propager le nom avant `CreateZone`.
    ///
    /// Le meneur résout le nom de l'esclave sur son propre routeur avant de
    /// l'appeler. Un lien de session `ALL_NAMES` vers le meneur propage ce nom
    /// (voir `docs/zones.md`). Le routeur de référence n'ouvre pas ce lien
    /// tout seul pour un simple `AdvertiseName`.
    pub link: Option<String>,
    /// Adresse IP annoncée dans `SetZoneLead`.
    pub time_server_ip: String,
    /// Port annoncé dans `SetZoneLead`.
    pub time_server_port: u16,
    /// Interprétation de `SetZoneLead`.
    pub set_zone_lead_mode: SetZoneLeadMode,
    /// Intervalle de réémission de l'annonce `About`, en secondes.
    ///
    /// `None` (défaut) n'émet l'annonce qu'au démarrage en simple découverte,
    /// et toutes les 5 secondes quand `--link` est utilisé (le meneur a besoin
    /// d'une annonce récente). Les routeurs AllJoyn conservent les signaux
    /// sessionless et les rejouent aux abonnés tardifs ; réémettre fait
    /// créer/détruire par le routeur de référence de nouveaux noms
    /// `org.alljoyn.sl…`, d'où des `Lost`/`FoundAdvertisedName` en boucle.
    pub about_interval: Option<u64>,
}

impl Options {
    /// Analyse les arguments. Renvoie `Ok(None)` si l'aide a été demandée.
    pub fn parse<I>(args: I) -> Result<Option<Self>, String>
    where
        I: IntoIterator<Item = String>,
    {
        let mut router = "127.0.0.1:9955".to_owned();
        let mut display_name = "Demo AllPlay".to_owned();
        // Le routeur de référence de `rs-alljoyn` refuse les tirets dans les
        // noms bien connus. L'identifiant par défaut est donc un UUID compact
        // de 32 caractères hexadécimaux, sans tiret.
        let mut device_id = Uuid::new_v4().simple().to_string();
        let mut instance = short_token(9);
        let mut zone_id = short_token(16);
        let mut media_ports = vec![1, 2, 3];
        let mut system_endpoint = true;
        let mut capture_ports = crate::capture::DEFAULT_PORTS.to_vec();
        let mut passive = false;
        let mut join = None;
        let mut link = None;
        let app_id = Uuid::new_v4();
        let mut time_server_ip = "127.0.0.1".to_owned();
        let mut time_server_port = 0u16;
        let mut set_zone_lead_mode = SetZoneLeadMode::Slave;
        let mut about_interval = None;

        let mut args = args.into_iter();
        while let Some(argument) = args.next() {
            match argument.as_str() {
                "-h" | "--help" => return Ok(None),
                "--router" => router = next_value(&mut args, "--router")?,
                "--name" => display_name = next_value(&mut args, "--name")?,
                "--device-id" => device_id = next_value(&mut args, "--device-id")?,
                "--instance" => instance = next_value(&mut args, "--instance")?,
                "--zone-id" => zone_id = next_value(&mut args, "--zone-id")?,
                "--media-ports" => {
                    let value = next_value(&mut args, "--media-ports")?;
                    media_ports = parse_media_ports(&value)?;
                }
                "--no-system" => system_endpoint = false,
                "--capture-ports" => {
                    let value = next_value(&mut args, "--capture-ports")?;
                    capture_ports = crate::capture::parse_ports(&value)?;
                }
                "--passive" => passive = true,
                "--join" => join = Some(next_value(&mut args, "--join")?),
                "--link" => link = Some(next_value(&mut args, "--link")?),
                "--time-server-ip" => time_server_ip = next_value(&mut args, "--time-server-ip")?,
                "--about-interval" => {
                    let value = next_value(&mut args, "--about-interval")?;
                    about_interval = Some(
                        value
                            .parse()
                            .map_err(|_| format!("intervalle About invalide : {value}"))?,
                    );
                }
                "--time-server-port" => {
                    let value = next_value(&mut args, "--time-server-port")?;
                    time_server_port = value
                        .parse()
                        .map_err(|_| format!("port de serveur de temps invalide : {value}"))?;
                }
                "--set-zone-lead" => {
                    let value = next_value(&mut args, "--set-zone-lead")?;
                    set_zone_lead_mode = match value.as_str() {
                        "slave" => SetZoneLeadMode::Slave,
                        "lead" => SetZoneLeadMode::Lead,
                        _ => {
                            return Err(format!(
                                "valeur invalide pour --set-zone-lead : {value} (attendu : slave ou lead)"
                            ))
                        }
                    };
                }
                other => return Err(format!("argument inconnu : {other}")),
            }
        }

        // Les lecteurs réels utilisent un UUID avec tirets dans le nom de
        // service (`net.allplay.MediaPlayer.i<uuid-avec-tirets>`). Le routeur de
        // référence C++ les accepte ; le routeur `rs-alljoyn` les refuse
        // encore, d'où la possibilité de passer un identifiant compact.
        if !device_id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
        {
            return Err(format!(
                "identifiant de device invalide : {device_id} (lettres, chiffres et tirets uniquement)"
            ));
        }
        if instance.is_empty()
            || !instance
                .chars()
                .all(|character| character.is_ascii_alphanumeric())
            || instance.starts_with(|character: char| character.is_ascii_digit())
        {
            return Err(format!(
                "suffixe d'instance invalide : {instance} \
                 (lettres et chiffres, premier caractère alphabétique)"
            ));
        }

        Ok(Some(Self {
            router,
            display_name,
            device_id,
            instance,
            zone_id,
            media_ports,
            system_endpoint,
            capture_ports,
            passive,
            join,
            link,
            app_id,
            time_server_ip,
            time_server_port,
            set_zone_lead_mode,
            about_interval,
        }))
    }

    /// Nom de service bien connu du endpoint média.
    pub fn media_service_name(&self) -> String {
        format!(
            "net.allplay.MediaPlayer.i{}.{}",
            self.device_id, self.instance
        )
    }

    /// Identifiant de zone d'un lecteur : le nom média sans suffixe
    /// d'instance.
    ///
    /// Les lecteurs réels attendent cette forme dans `CreateZone` : le meneur
    /// retrouve l'annonce `net.allplay.MediaPlayer.i<deviceId>.<instance>` à
    /// partir de ce préfixe. Passer le nom complet fait seulement enregistrer
    /// une chaîne inconnue, sans contact avec l'esclave.
    pub fn media_service_base(&self) -> String {
        format!("net.allplay.MediaPlayer.i{}", self.device_id)
    }

    /// Nom de service bien connu du endpoint système.
    pub fn system_service_name(&self) -> String {
        format!(
            "net.allplay.mcu_system.i{}.{}",
            self.device_id, self.instance
        )
    }

    /// Aide de la ligne de commande.
    pub fn help() -> &'static str {
        "Lecteur AllPlay factice pour observer le protocole des zones.

Usage : demo-server [OPTIONS]

Options :
  --router <ADRESSE>        Routeur AllJoyn (défaut : 127.0.0.1:9955)
  --name <NOM>              Nom affiché du lecteur (défaut : Demo AllPlay)
  --device-id <ID>          Identifiant de device stable (défaut : UUID aléatoire)
  --instance <SUFFIXE>      Suffixe d'instance du nom (défaut : aléatoire)
  --zone-id <ID>            Identifiant de zone initial (défaut : aléatoire)
  --media-ports <LISTE>     Ports de session média à lier, séparés par des
                            virgules, parmi 1,2,3 (défaut : 1,2,3 ; le premier
                            est annoncé dans About)
  --no-system               Ne pas enregistrer l'endpoint système (port 1000)
  --capture-ports <LISTE>   Ports annexes écoutés en TCP et UDP (défaut : 2870,8080,8086,8087 ; « none » pour désactiver)
  --passive                 Ne rien rechercher et ne s'abonner à aucun signal : aucun lien sortant
  --join <MENEUR>           Rejoindre une zone en appelant CreateZone sur ce meneur
  --link <MENEUR>           Établir un lien ALL_NAMES vers ce meneur pour propager notre nom
  --time-server-ip <IP>     IP annoncée dans SetZoneLead (défaut : 127.0.0.1)
  --time-server-port <PORT> Port annoncé dans SetZoneLead (défaut : 0)
  --set-zone-lead <MODE>    Interprétation de SetZoneLead : slave (défaut) ou lead
  --about-interval <SECONDES> Réémet l'annonce About tous les N s (défaut : 5
                            avec --link, sinon une seule émission ; les routeurs
                            rejouent les signaux sessionless aux abonnés tardifs)
  -h, --help                Affiche cette aide

Pendant l'exécution, les commandes suivantes sont lues sur l'entrée standard :
  state                     Affiche l'état de zone local
  join <MENEUR> [ESCLAVES]  Appelle CreateZone sur un meneur ; l'esclave annoncé
                            est ce lecteur par défaut. Un second argument, ou une
                            liste séparée par des virgules, permet de tester la
                            réaction du meneur à d'autres esclaves.
  create <ESCLAVE,...>      Crée une zone locale et tente SetZoneLead sur les esclaves
  release                   Quitte la zone locale ou distante
  signal slave-state <état> <url> [timestamp] [startTime] [currentPosition] [nextStream]
                            Envoie SlaveState aux esclaves de la zone locale
  signal ready [LATENCE]    Émet PlayerReady
  signal out-of-data        Émet SlaveOutOfData
  mode slave|lead           Change l'interprétation de SetZoneLead
  zone-lead-return <ENTIER|horloge>
                            Force la valeur renvoyée par SetZoneLead
  help                      Affiche les commandes
  quit                      Quitte

Les noms de service peuvent être abrégés : « demo » est remplacé par le nom
complet de ce serveur dans les commandes join et create."
    }
}

fn next_value<I>(args: &mut I, option: &str) -> Result<String, String>
where
    I: Iterator<Item = String>,
{
    args.next()
        .ok_or_else(|| format!("valeur manquante pour {option}"))
}

fn parse_media_ports(value: &str) -> Result<Vec<u16>, String> {
    let mut ports = Vec::new();
    for part in value.split(',') {
        let port = part
            .trim()
            .parse::<u16>()
            .map_err(|_| format!("port de session média invalide : {part}"))?;
        if !(1..=3).contains(&port) {
            return Err(format!("port de session média hors plage (1 à 3) : {port}"));
        }
        if ports.contains(&port) {
            return Err(format!("port de session média en double : {port}"));
        }
        ports.push(port);
    }
    if ports.is_empty() {
        return Err("liste de ports de session média vide".to_owned());
    }
    Ok(ports)
}

/// Génère un jeton alphanumérique court.
pub(crate) fn short_token(len: usize) -> String {
    /// Le premier caractère d'un élément de nom AllJoyn doit être alphabétique.
    const INITIAL: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let uuid = Uuid::new_v4();
    uuid.as_bytes()
        .iter()
        .take(len)
        .enumerate()
        .map(|(index, byte)| {
            let alphabet = if index == 0 { INITIAL } else { ALPHABET };
            alphabet[*byte as usize % alphabet.len()] as char
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Options {
        Options::parse(args.iter().map(|argument| (*argument).to_owned()))
            .expect("arguments valides")
            .expect("aide non demandée")
    }

    #[test]
    fn explicit_identity_drives_the_service_names() {
        let options = parse(&[
            "--device-id",
            "00000000000000000000000000000001",
            "--instance",
            "instance1",
            "--zone-id",
            "zone000000000001",
            "--name",
            "Salon de test",
        ]);

        assert_eq!(
            options.media_service_name(),
            "net.allplay.MediaPlayer.i00000000000000000000000000000001.instance1"
        );
        assert_eq!(
            options.system_service_name(),
            "net.allplay.mcu_system.i00000000000000000000000000000001.instance1"
        );
        assert_eq!(
            options.media_service_base(),
            "net.allplay.MediaPlayer.i00000000000000000000000000000001"
        );
        assert_eq!(options.display_name, "Salon de test");
    }

    #[test]
    fn system_endpoint_can_be_disabled() {
        let options = parse(&["--no-system"]);
        assert!(!options.system_endpoint);
    }

    #[test]
    fn media_ports_default_to_all_three_and_can_be_restricted() {
        assert_eq!(parse(&[]).media_ports, vec![1, 2, 3]);
        assert_eq!(parse(&["--media-ports", "3"]).media_ports, vec![3]);
        assert_eq!(parse(&["--media-ports", "1, 3"]).media_ports, vec![1, 3]);
        assert!(Options::parse(["--media-ports".to_owned(), "4".to_owned()]).is_err());
        assert!(Options::parse(["--media-ports".to_owned(), "2,2".to_owned()]).is_err());
        assert!(Options::parse(["--media-ports".to_owned(), "x".to_owned()]).is_err());
    }

    #[test]
    fn capture_ports_default_and_disable() {
        assert_eq!(parse(&[]).capture_ports, vec![2870, 8080, 8086, 8087]);
        assert!(parse(&["--capture-ports", "none"]).capture_ports.is_empty());
        assert_eq!(
            parse(&["--capture-ports", "1900, 5353"]).capture_ports,
            vec![1900, 5353]
        );
    }

    #[test]
    fn passive_mode_is_opt_in() {
        assert!(!parse(&[]).passive);
        assert!(parse(&["--passive"]).passive);
    }

    #[test]
    fn set_zone_lead_mode_is_configurable() {
        assert_eq!(parse(&[]).set_zone_lead_mode, SetZoneLeadMode::Slave);
        assert_eq!(
            parse(&["--set-zone-lead", "lead"]).set_zone_lead_mode,
            SetZoneLeadMode::Lead
        );
    }

    #[test]
    fn about_interval_defaults_follow_the_scenario() {
        assert_eq!(parse(&[]).about_interval, None);
        assert_eq!(parse(&["--about-interval", "30"]).about_interval, Some(30));
    }

    #[test]
    fn help_is_reported_without_options() {
        let parsed = Options::parse(["--help".to_owned()]);
        assert!(matches!(parsed, Ok(None)));
    }

    #[test]
    fn invalid_values_are_rejected() {
        assert!(Options::parse(["--time-server-port".to_owned(), "x".to_owned()]).is_err());
        assert!(Options::parse(["--set-zone-lead".to_owned(), "x".to_owned()]).is_err());
        assert!(Options::parse(["--inconnu".to_owned()]).is_err());
        assert!(Options::parse(["--instance".to_owned(), "2gVWtoDDT".to_owned()]).is_err());
        assert!(Options::parse(["--instance".to_owned(), String::new()]).is_err());
        assert!(Options::parse(["--about-interval".to_owned(), "x".to_owned()]).is_err());
    }

    #[test]
    fn random_instance_starts_with_a_letter() {
        for _ in 0..200 {
            let token = short_token(9);
            assert_eq!(token.len(), 9);
            assert!(
                token.starts_with(|character: char| character.is_ascii_alphabetic()),
                "suffixe invalide : {token}"
            );
            assert!(token
                .chars()
                .all(|character| character.is_ascii_alphanumeric()));
        }
    }
}
