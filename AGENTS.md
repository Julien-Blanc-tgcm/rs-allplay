# Guide pour les agents

## Objectif du dépôt

Ce dépôt implémente **AllPlay** en Rust, au-dessus du crate
[`alljoyn`](../rs-alljoyn) : transport TCP, découverte, sessions, signaux,
introspection et services AllJoyn.

AllPlay est un protocole audio multi-zones (multi-room) de Qualcomm. Il n'est
pas décrit publiquement et le framework AllPlay de Qualcomm n'est pas
distribué en code source. L'implémentation est donc reconstituée à partir du
trafic AllJoyn, des données d'introspection du device et d'implémentations
tierces. Référence utile :
[`dotMorten/AllPlayMediaPlayer`](https://github.com/dotMorten/AllPlayMediaPlayer).

Ne pas inventer d'interface, de nom de méthode ou de sémantique : s'appuyer sur
les XML d'introspection réels et sur les sources ou traces disponibles.

## Structure

```
.
├── crates/
│   └── allplay-client-base/ # implémentation AllPlay (bibliothèque)
├── introspection/     # XML d'introspection relevés sur un device AllPlay réel
├── Cargo.toml         # workspace Rust
└── LICENSE            # BSL-1.0
```

- `crates/allplay-client-base/` : briques propres à AllPlay. Le crate réexporte `alljoyn`
  (`allplay_client_base::alljoyn`). Les futurs crates vont dans `crates/` et doivent être
  ajoutés à `members` dans le `Cargo.toml` du workspace.
- `introspection/` : relevés XML de référence, un fichier par objet AllJoyn,
  organisés par endpoint (`port-1000/`, `port-1/`). Voir
  `introspection/README.md`. Ces fichiers décrivent le device réel, ne pas les
  modifier pour faire passer du code.
- Le crate `alljoyn` vit dans le dépôt voisin `../rs-alljoyn` et est importé
  par chemin. Ne pas le modifier depuis ce dépôt : toute évolution
  d'AllJoyn doit être demandée et traitée dans `rs-alljoyn`.

## Consignes de collaboration et de commit

- **Interdiction de committer directement dans `main`.** Tout changement doit
  passer par une branche dédiée et être supervisé par le relecteur humain
  avant fusion.
- Ne pas créer de commit, de push ou de fusion sans demande explicite de
  l'utilisateur. À la fin d'une intervention qui laisse des changements non
  committés, le signaler clairement dans la réponse finale.
- Même quand un commit est demandé, ne jamais viser `main` : proposer une
  branche et laisser la relecture humaine décider de la fusion.
- Tout commit produit par un agent doit inclure un trailer
  `Co-authored-by: <nom de l'agent> <adresse>` en utilisant le nom de l'agent
  qui a réellement travaillé (jamais un nom générique), afin de tracer la
  génération assistée.
- Signaler les choix protocolaires incertains plutôt que de les masquer.
- Ne pas inclure de données réelles d'un device ou d'un réseau personnel
  (SSID, adresses IP ou MAC, nom de device, identifiant de session, etc.) dans
  les tests ou les messages de commit. Les remplacer par des valeurs d'exemple
  non identifiantes : plages de documentation IP (`192.0.2.0/24`,
  `198.51.100.0/24`, `203.0.113.0/24`), adresses MAC localement administrées
  (`02:00:00:00:00:01`), SSID générique comme `example-network`, etc.

## Réutilisation et dépendances

- **Privilégier l'utilisation du code existant ou d'un crate externe à une
  réécriture.** Ordre de préférence :
  1. code déjà présent dans ce workspace ou dans `alljoyn` ;
  2. crate externe maintenu et compatible avec la licence BSL-1.0 ;
  3. nouvelle implémentation locale, seulement si rien ne convient.
- Ne réécrire ou réimplémenter du code que si l'utilisateur le demande
  explicitement, notamment pour réduire les dépendances.
- Avant d'ajouter une dépendance, vérifier sa licence (compatible BSL-1.0),
  son état de maintenance et sa réelle valeur ajoutée.
- Ne pas dupliquer les primitives de transport, d'encodage, de sessions ou
  d'introspection déjà fournies par `alljoyn`.

## Conventions de code

- Rust edition 2021, licence BSL-1.0 ; conserver l'en-tête
  `// SPDX-License-Identifier: BSL-1.0` dans les sources.
- Documentation et messages destinés aux utilisateurs en français, comme le
  reste du dépôt ; identifiants et API en anglais.
- Respecter la structure, le nommage et le style du code environnant.
- Garder les valeurs et signatures AllPlay conformes aux XML de
  `introspection/` (noms d'interfaces, méthodes, signaux, propriétés et
  signatures).

## Vérifications

Après une modification Rust, exécuter depuis la racine du workspace :

```sh
cargo fmt --all
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
```

Lancer aussi `cargo test --doc` si la documentation contient des exemples.

Avec un routeur AllJoyn et un device AllPlay disponibles, des essais réels
peuvent être menés via les exemples de `rs-alljoyn` :

```sh
cargo run --example alljoyn_console -- 127.0.0.1:9955
```

## Limites connues

- Le protocole AllPlay n'est pas documenté publiquement ; toute découverte
  doit être tracée et justifiée.
- L'authentification AllJoyn implémentée par `rs-alljoyn` est actuellement
  `ANONYMOUS`.
- Les XML de `introspection/` proviennent d'un seul device et peuvent varier
  selon les modèles ou versions de firmware.
