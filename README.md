# rs-allplay

Implémentation d'AllPlay en Rust, au-dessus du crate
[`alljoyn`](../rs-alljoyn) (transport, sessions, découverte, introspection et
services).

AllPlay est un protocole audio multi-zones (multi-room) développé par
Qualcomm. Il n'est pas décrit publiquement et le framework AllPlay fourni par
Qualcomm n'est pas disponible en code source. Comme AllPlay repose sur AllJoyn,
une partie de son fonctionnement peut toutefois être reconstituée à partir de
son trafic et d'implémentations tierces. Une référence utile est le projet
[`AllPlayMediaPlayer`](https://github.com/dotMorten/AllPlayMediaPlayer), un
serveur AllPlay pour Windows et Raspberry Pi.

Ce dépôt regroupe les crates dédiés à AllPlay, indépendamment de
l'implémentation AllJoyn.

## Structure du dépôt

```
.
├── crates/
│   ├── allplay-client-base/  # briques du protocole AllPlay (clients typés)
│   ├── allplay-media/        # zones et lecteurs reconstruits par découverte
│   └── allplay-server-base/  # serveur AllPlay basé sur les macros de service AllJoyn
├── introspection/     # XML d'introspection relevés sur un device AllPlay réel
├── Cargo.toml         # workspace
└── LICENSE            # BSL-1.0
```

## Démarrage

Le workspace dépend du crate `alljoyn` par chemin (`../rs-alljoyn`) :

```sh
cargo build
cargo test
```

## Ajouter la dépendance

```toml
[dependencies]
allplay-client-base = { path = "chemin/vers/rs-allplay/crates/allplay-client-base" }
```

Le crate réexporte `alljoyn`, le transport reste donc accessible via
`allplay_client_base::alljoyn`.

## Clients AllPlay

Les clients typés reprennent les interfaces relevées dans `introspection/`.
Chaque client cible un objet AllJoyn et expose ses méthodes, ses signaux typés
et ses propriétés (`org.freedesktop.DBus.Properties`) :

| Client | Interface | Objet |
| --- | --- | --- |
| `MediaPlayerClient` | `net.allplay.MediaPlayer` | `/net/allplay/MediaPlayer` |
| `ZoneManagerClient` | `net.allplay.ZoneManager` | `/net/allplay/MediaPlayer` |
| `McuClient` | `net.allplay.MCU` | `/net/allplay/MediaPlayer` |
| `VolumeClient` | `org.alljoyn.Control.Volume` | `/net/allplay/MediaPlayer` |
| `FirmwareClient` | `net.allplay.Firmware` | `/net/allplay/Firmware` |
| `McuSystemClient` | `net.allplay.mcu_system` | `/net/allplay/mcu_system` |
| `BluetoothControlClient` | `net.allplay.mcu_system.Bluetooth.Control` | `/net/allplay/mcu_system` |

Les quatre premiers clients visent le endpoint média (port de session `1`), les
trois suivants le endpoint système (port de session `1000`). Le nom unique du
device est fourni par la découverte : les constructeurs `new` ne définissent
qu'une destination par défaut, il faut donc en pratique utiliser
`for_service` avec le nom unique et l'identifiant de session obtenus par
`join_session` :

```rust,ignore
use allplay_client_base::alljoyn::BusAttachment;
use allplay_client_base::{constants::MEDIA_PLAYER_PORT, MediaPlayerClient, VolumeClient};

let bus = BusAttachment::new();
bus.connect_tcp("127.0.0.1:9955").await?;

let unique_name = ":example.device";
let session_id = bus.join_session(unique_name, MEDIA_PLAYER_PORT).await?;

let player = MediaPlayerClient::for_service(&bus, unique_name).with_session_id(session_id);
let (_, _, _, zone) = player.get_player_info().await?;
println!("zone {}", zone.zone_id);

let volume = VolumeClient::for_service(&bus, unique_name).with_session_id(session_id);
volume.adjust_volume_percent(-10.0).await?;
```

Les signaux suivent la même convention que les méthodes : pour un signal à
plusieurs arguments, `recv()` renvoie un tuple.

```rust,ignore
let mut changes = player.play_state_changed().await?;
let state = changes.recv().await?;
println!("état : {}", state.state);
```

Les structures AllJoyn composées (`MediaItem`, `PlayState`, `ZoneInfo`,
`BatteryState`, `NetworkInfo`, ...) sont dans `allplay_client_base::types` et sont
réexportées à la racine du crate.

## Zones et lecteurs AllPlay

Le crate `allplay-media` s'appuie sur les clients ci-dessus pour reconstruire
le découpage multi-room à partir de la découverte AllJoyn :

- chaque `Player` est identifié par son `deviceId`, extrait de son nom de
  service bien connu `net.allplay.MediaPlayer.i<deviceId>` ;
- une `Zone` expose son lecteur maître et ses lecteurs esclaves ;
- un lecteur dont le maître n'a pas encore été découvert reste dans la zone
  spéciale `NoZone`, créée dès le départ ;
- dès qu'un maître est découvert, ses esclaves quittent `NoZone` et rejoignent
  sa zone.

`Discovery` combine deux sources selon ce que le routeur expose :

- avec le routeur AllJoyn de référence, `FindAdvertisedName` fournit directement
  les noms bien connus des lecteurs ; une session est ouverte sur chacun et
  `GetPlayerInfo` remplit la zone ;
- avec un routeur qui ne rediffuse pas ces noms, les annonces `About` servent
  de source : le nom bien connu est retrouvé auprès du routeur émetteur
  (`ListNames` puis `GetNameOwner`), puis la session est ouverte de la même
  façon.

Ce second chemin est nécessaire car les devices AllPlay de Qualcomm n'émettent
pas toujours de `FoundAdvertisedName` à travers un simple lien de routage. Les
appels de résolution sont bornés dans le temps : le routeur de référence ne
répond pas aux interrogations du démon d'un routeur distant, et une attente
infinie empêcherait de traiter les noms qu'il annonce. Le répertoire `Zones`
peut aussi être rempli manuellement, ce qui facilite les tests et les
applications qui disposent déjà de leurs propres informations de découverte.

Le `deviceId` d'un lecteur (la partie `<deviceId>` du nom de service
`net.allplay.MediaPlayer.i<deviceId>`) identifie durablement le device. En
revanche, le suffixe d'instance du nom bien connu et le `zoneId` rapporté par
`GetPlayerInfo` peuvent changer au redémarrage. `PlayerId` ne conserve donc que
le `deviceId` pour identifier un lecteur ; le nom complet reste disponible dans
`Player::service_name` et le nom unique de session dans `Player::unique_name`.

L'exemple `discover_zones` affiche l'arborescence des zones après cinq
secondes de découverte :

```sh
cargo run -p allplay-media --example discover_zones
cargo run -p allplay-media --example discover_zones -- 192.0.2.10:9955
```

```rust,ignore
use allplay_media::alljoyn::BusAttachment;
use allplay_media::Discovery;

let bus = BusAttachment::new();
bus.connect_tcp("127.0.0.1:9955").await?;

let mut discovery = Discovery::new(&bus);
discovery
    .run(|zones| {
        for zone in zones.zones() {
            println!(
                "zone {} : {} ({} esclave(s))",
                zone.zone_id(),
                zone.lead().id.device_id(),
                zone.slaves().len()
            );
        }
        for player in zones.no_zone().players() {
            println!("orphelin : {}", player.id.device_id());
        }
    })
    .await?;
```

Le rôle d'un lecteur est déduit du variant `leadPlayer` de `ZoneInfo` : une
chaîne désigne le nom du maître, toute autre signature indique que le lecteur
est lui-même maître. Cette sémantique est reconstituée depuis l'implémentation
tierce [Tchaikovsky](https://github.com/dominicdesu/tchaikovsky) ; elle n'est
pas documentée publiquement par Qualcomm.

## Serveur AllPlay

Le crate `allplay-server-base` expose l'autre face du protocole : il publie les
interfaces relevées dans `introspection/` avec les macros de service
d'`alljoyn`. Il fournit deux services :

| Service | Interfaces | Objet(s) | Port |
| --- | --- | --- | --- |
| `MediaPlayerService` | `net.allplay.MediaPlayer`, `net.allplay.ZoneManager`, `net.allplay.MCU`, `org.alljoyn.Control.Volume` | `/net/allplay/MediaPlayer` | `1` |
| `SystemService` | `net.allplay.Firmware`, `net.allplay.mcu_system`, `net.allplay.mcu_system.Bluetooth.Control` | `/net/allplay/Firmware`, `/net/allplay/mcu_system` | `1000` |

La logique applicative n'est pas codée dans le crate : chaque interface est
associée à un trait (`MediaPlayerHandler`, `ZoneManagerHandler`, `McuHandler`,
`VolumeHandler`, `FirmwareHandler`, `McuSystemHandler`,
`BluetoothControlHandler`). Toutes les méthodes ont une implémentation par
défaut qui répond `NotSupported`, il suffit donc de redéfinir celles que le
device prend en charge :

```rust,ignore
use allplay_server_base::{
    alljoyn::BusAttachment, McuHandler, MediaPlayerHandler, MediaPlayerService,
    VolumeHandler, ZoneManagerHandler,
};

struct Device;

impl MediaPlayerHandler for Device {
    async fn play(
        &self,
        _item_index: i32,
        _start_position_msecs: i64,
        _pause_state_only: bool,
    ) -> allplay_server_base::HandlerResult<()> {
        // Démarrer la lecture...
        Ok(())
    }

    async fn version(&self) -> allplay_server_base::HandlerResult<u16> {
        Ok(1)
    }
}

impl ZoneManagerHandler for Device {}
impl McuHandler for Device {}
impl VolumeHandler for Device {}

let bus = BusAttachment::new();
bus.connect_tcp("127.0.0.1:9955").await?;

let service = MediaPlayerService::new(Device);
let mut registration = service
    .register_alljoyn_as(&bus, ":example.device")
    .await?;

loop {
    tokio::select! {
        incoming = bus.receive() => {
            let message = incoming?;
            if !service.dispatch_alljoyn(&bus, &message).await? {
                // Le message ne concerne pas cet endpoint.
            }
        }
        event = registration.sessions.recv() => {
            // Répondre aux demandes de session.
        }
    }
}
```

L'application garde la main sur la boucle Tokio, les sessions et les noms de
service : les services ne prennent qu'un `&BusAttachment` et ne bloquent pas.
Les émetteurs de signaux et de `PropertiesChanged` générés par les macros sont
accessibles via les objets exposés par les services, par exemple
`service.media_player().org_alljoyn_control_volume_volume_changed(&bus, 42)`
ou, pour un signal sans argument,
`service.media_player().emit_media_player_end_of_playback(&bus)`.

Les interfaces d'un même objet sont regroupées dans une seule structure
annotée par la macro : `MediaPlayerObject` pour `/net/allplay/MediaPlayer`,
`FirmwareObject` et `McuSystemObject` pour les deux objets du endpoint système.
Les propriétés homonymes (`Version`, `Enabled`) conservent leur nom AllJoyn
mais reçoivent des méthodes Rust distinctes ; la macro préfixe les émetteurs
`PropertiesChanged` par le nom de l'interface. Les descriptions d'objets
produites par les macros sont rassemblées pour une inscription et une annonce
`About` uniques. Les méthodes `Firmware.Update` et `Firmware.UpdateFromURL`
sont déclarées avec `no_reply = true` et portent donc l'annotation
`org.freedesktop.DBus.Method.NoReply` dans l'introspection.

Limites actuelles : les interfaces AllJoyn standard (`org.alljoyn.About`,
`org.alljoyn.Config`, `org.alljoyn.Onboarding`, `org.alljoyn.Icon`) ne sont pas
encore exposées côté serveur, seule l'annonce `About` est émise à
l'enregistrement ; le dispatch généré par `alljoyn` renvoie encore une réponse
vide aux méthodes `NoReply`.

## État du projet

Le crate `allplay-client-base` fournit les clients des interfaces exposées par un device
AllPlay réel, conformément aux XML de `introspection/`. Les interfaces AllJoyn
standard (`org.alljoyn.About`, `org.alljoyn.Config`, `org.alljoyn.Onboarding`,
`org.alljoyn.Icon`) ne sont pas encore couvertes.


## Licence

BSL-1.0
