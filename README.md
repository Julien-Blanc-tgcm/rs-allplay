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
│   └── allplay/       # briques du protocole AllPlay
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
allplay = { path = "chemin/vers/rs-allplay/crates/allplay" }
```

Le crate réexporte `alljoyn`, le transport reste donc accessible via
`allplay::alljoyn`.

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
use allplay::alljoyn::BusAttachment;
use allplay::{constants::MEDIA_PLAYER_PORT, MediaPlayerClient, VolumeClient};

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
`BatteryState`, `NetworkInfo`, ...) sont dans `allplay::types` et sont
réexportées à la racine du crate.

## État du projet

Le crate `allplay` fournit les clients des interfaces exposées par un device
AllPlay réel, conformément aux XML de `introspection/`. Les interfaces AllJoyn
standard (`org.alljoyn.About`, `org.alljoyn.Config`, `org.alljoyn.Onboarding`,
`org.alljoyn.Icon`) ne sont pas encore couvertes.


## Licence

BSL-1.0
