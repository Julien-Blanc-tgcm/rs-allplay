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

## État du projet

Le squelette du workspace est en place ; les interfaces et services AllPlay
(`org.allplay.*`) seront ajoutés au crate `allplay` au fur et à mesure.

## Licence

BSL-1.0
