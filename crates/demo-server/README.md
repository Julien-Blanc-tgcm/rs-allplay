# demo-server

Lecteur AllPlay factice destiné à l'observation du protocole
`net.allplay.ZoneManager`.

Le binaire s'appuie sur `allplay-server-base` : il expose un endpoint média
(ports de session `1`, `2` et `3` par défaut, configurables avec
`--media-ports`) et un endpoint système (port `1000`), se fait découvrir
comme un lecteur AllPlay, puis trace tous les messages AllJoyn entrants. Il ne
lit aucun fichier audio : les méthodes de lecture répondent succès et ne font
que mettre à jour un état local.

L'objectif est de comprendre comment des lecteurs réels forment une zone, en
particulier l'enchaînement `CreateZone` → `SetZoneLead` → `OnZoneChanged`, et
la forme exacte du variant `zoneInfo` renvoyé par `GetPlayerInfo`.

Comme un lecteur physique, le serveur utilise **deux connexions AllJoyn
distinctes**, donc deux noms uniques : l'une porte l'endpoint média sur le port
de session `1`, l'autre l'endpoint système sur le port `1000`. Une annonce
`About` ne décrit qu'un port à la fois et les clients indexent les annonces par
nom unique : une seule connexion ne pourrait donc exposer qu'un port, au gré
de l'ordre d'arrivée des annonces. Chaque connexion émet sa propre annonce
complète, avec ses objets et son port.

## Compilation et lancement

Depuis la racine du workspace :

```sh
cargo run -p demo-server -- --router 127.0.0.1:9955
```

Avec un routeur AllJoyn de référence déjà lancé. Le serveur affiche son nom de
service puis attend des commandes sur l'entrée standard.

Options principales :

| Option | Rôle |
| --- | --- |
| `--router <ADRESSE>` | Routeur AllJoyn (défaut : `127.0.0.1:9955`) |
| `--name <NOM>` | Nom affiché renvoyé par `GetPlayerInfo` |
| `--device-id <ID>` | Identifiant de device stable ; un UUID est tiré par défaut |
| `--instance <SUFFIXE>` | Suffixe d'instance du nom de service, non stable (doit commencer par une lettre) |
| `--zone-id <ID>` | Identifiant de zone initial |
| `--media-ports <LISTE>` | Ports de session média à lier, séparés par des virgules, parmi `1`, `2`, `3` (défaut : `1,2,3` ; le premier est annoncé dans `About`) |
| `--no-system` | N'enregistre pas l'endpoint système |
| `--join <MENEUR>` | Rejoint la zone d'un meneur dès le démarrage |
| `--link <MENEUR>` | Ouvre un lien `ALL_NAMES` vers ce meneur pour propager notre nom |
| `--time-server-ip <IP>` | IP annoncée dans `SetZoneLead` |
| `--time-server-port <PORT>` | Port annoncé dans `SetZoneLead` |
| `--set-zone-lead slave\|lead` | Interprétation de `SetZoneLead` (défaut : `slave`) |
| `--about-interval <SECONDES>` | Réémet l'annonce `About` tous les N s (défaut : `5` avec `--link`, sinon une seule émission) |

Le nom de service média suit le format observé
`net.allplay.MediaPlayer.i<deviceId>.<suffixe>`. Seul le `deviceId` est stable ;
le suffixe et l'identifiant de zone peuvent changer à chaque exécution.

## Commandes de la console

```text
state                     Affiche l'état de zone local
join <MENEUR> [ESCLAVES]  Appelle CreateZone sur un meneur (ce lecteur = esclave par défaut ; liste séparée par des virgules acceptée)
create <ESCLAVE,...>      Crée une zone locale et envoie SetZoneLead
release                   Libère la zone locale ou distante
signal slave-state <état> <url> [timestamp] [startTime] [currentPosition] [nextStream]
                          Envoie SlaveState aux esclaves de la zone locale
signal ready [LATENCE]    Émet PlayerReady
signal out-of-data        Émet SlaveOutOfData
signal volume-changed <N> Émet org.alljoyn.Control.Volume.VolumeChanged aux esclaves locaux
signal volume-mute <BOOL> Émet org.alljoyn.Control.Volume.MuteChanged
signal volume-enabled <BOOL>
                          Émet org.alljoyn.Control.Volume.EnabledChanged
signal master-volume-changed <N>
                          Émet net.allplay.MasterVolume.VolumeChanged
signal master-local-ratio <CLÉ=RATIO,...>
                          Émet net.allplay.MasterVolume.LocalRatioChanged
signal master-mute <BOOL> Émet net.allplay.MasterVolume.MuteChanged
signal master-enabled <BOOL>
                          Émet net.allplay.MasterVolume.EnabledChanged
mode slave|lead           Change l'interprétation de SetZoneLead
zone-lead-return <ENTIER|horloge>
                          Force la valeur renvoyée par SetZoneLead
quit                      Quitte
```

Les commandes `signal volume-*` et `signal master-*` n'émettent que sur les
sessions de zone ouvertes vers des esclaves locaux (celles créées par
`create`) ; sans esclave local, elles sont ignorées avec un message. Elles
servent à observer la réaction d'un lecteur réel aux signaux de volume. Le
`demo-server` n'implémente pas l'interface `net.allplay.MasterVolume` et ne
l'annonce pas : les signaux `master-*` sont émis à titre d'essai.

`--media-ports` permet de restreindre les ports média liés, par exemple `3`
seul ou `2` seul, pour observer quels ports un pair tente de joindre.

Les alias `demo` et `self` désignent le nom complet du serveur dans `join` et
`create`. Le second argument optionnel de `join` sert au diagnostic : il permet
de faire annoncer un autre lecteur comme esclave et de mesurer la réaction du
meneur sans impliquer ce serveur.

Pour rejoindre la zone d'un lecteur réel :

```text
join net.allplay.MediaPlayer.i<deviceId>.<suffixe>
```

Le serveur ouvre une session sur le port `1` du meneur, puis appelle
`CreateZone` en lui passant son propre nom comme unique esclave. Le meneur
poursuit ensuite le protocole : le serveur se contente d'accepter les sessions
entrantes et de tracer les appels et signaux qu'il reçoit.

### Le lien `ALL_NAMES` est nécessaire

Pour qu'un meneur puisse joindre ce lecteur, le nom bien connu de celui-ci doit
être importé dans le service de noms du bus du meneur. Une simple annonce ne
suffit pas : il faut ouvrir depuis le lecteur une session vers le port `1` du
meneur avec l'option de session `names = ALL_NAMES` (`0`). C'est le rôle de
l'option `--link` :

```sh
cargo run -p demo-server -- \
  --device-id 00000000000000000000000000000001 --instance demo00001 \
  --link net.allplay.MediaPlayer.i<deviceIdMeneur>.<instanceMeneur>
```

Sans ce lien, le meneur résout le nom de l'esclave sur son propre bus
(`NameHasNoOwner`), abandonne la session de zone au bout d'environ 10 secondes
et n'envoie jamais `SetZoneLead`. Le détail du protocole est décrit dans
[`docs/zones.md`](../../docs/zones.md).

Le meneur ne prend aussi en compte l'esclave qu'après avoir traité son annonce
`About` (qui porte le `DeviceId`). En simple découverte, le serveur l'émet une
fois au démarrage : les routeurs AllJoyn conservent les signaux sessionless et
les rejouent aux abonnés tardifs. Ne pas réémettre périodiquement sans raison :
le routeur de référence crée et détruit alors de nouveaux noms
`org.alljoyn.sl…` à chaque émission, ce qui provoque des
`LostAdvertisedName`/`FoundAdvertisedName` en boucle chez les clients (console
AllJoyn notamment). Le scénario de zone (`--link`) réémet automatiquement
toutes les 5 s, car le meneur n'utilise qu'une annonce récente ;
`--about-interval <SECONDES>` permet de changer ce délai.

Sur les lecteurs réels observés, `CreateZone` avec une liste d'esclaves non
vide ne répond qu'au bout d'une dizaine de secondes, puis le lecteur coupe
brièvement sa connexion au routeur : la réponse AllJoyn est perdue. Le serveur
attend donc son retour et vérifie que l'identifiant de zone a changé avant de
considérer la jonction réussie. La commande `join` est menée en tâche de fond
pour continuer à traiter les messages entrants pendant cette attente.

Pour fabriquer une zone locale et observer la réaction d'esclaves réels :

```text
create net.allplay.MediaPlayer.i<deviceId>.<suffixe>
```

Le serveur devient meneur local, émet `OnZoneChanged`, puis tente un
`SetZoneLead` vers chaque esclave avec l'IP et le port configurés. Cette
seconde étape est une hypothèse de travail : elle sert justement à voir si un
lecteur réel l'accepte et ce qu'il renvoie.

## Observations sur lecteurs réels

Les expériences menées avec deux lecteurs AllPlay derrière des réseaux
distincts, reliés par un routeur `rs-alljoyn` puis par le routeur de référence,
donnent le déroulé suivant.

* `CreateZone([])` sur un meneur répond en quelques dizaines de millisecondes
  et renvoie un nouvel identifiant de zone : c'est la libération de zone.
* `CreateZone([esclave])` répond en quelques centaines de millisecondes quand
  l'esclave est joignable, avec une valeur non nulle dans `a{si}`. Quand
  l'esclave ne l'est pas, la réponse arrive au bout d'environ 10 s avec la
  valeur `0`.
* Pour être joignable, l'esclave doit ouvrir un lien `ALL_NAMES` vers le port
  `1` du meneur (option `--link`) **et** le meneur doit avoir traité son annonce
  `About` contenant `DeviceId`. Sans cela, il résout le nom sur son propre bus,
  échoue, et n'appelle jamais l'esclave.
* Une fois joignable, le meneur joint le port `2` de l'esclave, envoie
  `SetZoneLead(zoneId, timeServerIp, timeServerPort)`, joint aussi le port `1`,
  appelle `GetPlayerInfo`, puis émet `OnZoneChanged` et `SlaveState` (toutes
  les 5 s). Un relevé antérieur mentionnait en plus un
  `Properties.GetAll("org.alljoyn.Control.Volume")` ; le test du 21/12 ne l'a
  pas reproduit, ni avec un esclave factice ni dans le sens inverse (voir
  [`docs/tests.md`](../../docs/tests.md), test 3).
* Le `zoneInfo` renvoyé par `GetPlayerInfo` du meneur contient alors la table
  `a{si}` des esclaves ; celle de l'esclave contient le nom de son meneur.
* Le meneur met en cache le nom unique de l'esclave : après la disparition d'un
  lecteur, il peut réessayer longuement ce nom mort, ce qui retarde la prise en
  compte d'un nouveau lecteur.

Ces points dépendent fortement de la topologie réseau : sur un même LAN, le
meneur joint directement ses esclaves. Le détail du protocole et les points
encore hypothétiques sont consignés dans [`docs/zones.md`](../../docs/zones.md).

## Format des traces

Chaque message entrant est affiché sur une ligne :

```text
[    1.234s] << appel   :abcd.2 -> :demo.1  ses=4  /net/allplay/MediaPlayer  net.allplay.ZoneManager.SetZoneLead  sig="squ"  corps=["zone", "192.0.2.10", 5000]
```

* `<<` : message reçu du bus, corps décodé et tronqué à 1600 caractères ;
* `>>` : appel ou signal émis explicitement par le serveur ;
* `--` : information locale (handler, session, console) ;
* `!!` : message perdu par le canal de diffusion.

`alljoyn` n'expose pas de point d'observation des messages sortants. Les
réponses générées par le dispatch des services ne sont donc pas tracées au
niveau du bus : seuls les handlers et les appels/signaux émis explicitement le
sont. Pour une capture exhaustive du trafic, lancer le routeur de référence
avec sa propre trace transport, en complément.

## Hypothèses protocolaires

Ces hypothèses sont reconstituées à partir de l'introspection, de
`Tchaikovsky` (contrôleur Java) et de `Saillplay` (client Sailfish), et non
d'une documentation Qualcomm. Elles sont volontairement visibles dans le code
pour être invalidées par l'expérience.

1. **`CreateZone(slaves)` est appelé sur le futur meneur.** Il renvoie
   `(zoneId, timestamp, a{si})` et le meneur est le lecteur qui a reçu
   l'appel. `Tchaikovsky` et `Saillplay` utilisent tous deux cette lecture.
2. **`SetZoneLead(zoneId, timeServerIp, timeServerPort)` est appelé par le
   meneur sur chaque esclave.** C'est désormais observé : l'appel arrive sur la
   session du port `2`, avec le nom unique du meneur comme expéditeur, et son
   retour est l'horodatage de l'esclave. L'alternative (« le contrôleur promeut
   ce lecteur en meneur ») reste testable avec `--set-zone-lead lead`.
3. **`OnZoneChanged(zoneId, timestamp, a{si})` diffuse la composition de la
   zone.** Le variant `zoneInfo` de `GetPlayerInfo` contient la table des
   esclaves (`a{si}`) quand le lecteur est meneur, et une chaîne quand il est
   esclave. La forme exacte de cette chaîne sur un vrai esclave (nom complet du
   meneur ou identifiant de device) reste à confirmer ; le meneur accepte en
   tout cas la valeur renvoyée par ce serveur.
4. **L'unité de `timestamp` n'est pas confirmée.** Le serveur renvoie des
   millisecondes depuis l'époque Unix tronquées en `i32`, ce qui suffit à un
   meneur pour calculer un décalage relatif.

`dotMorten/AllPlayMediaPlayer` ne permet pas de vérifier ces points : son
`Service.ZoneManager.cs` renvoie explicitement un échec pour `CreateZone` et
désactive le gestionnaire de zones. Les informations de zone viennent donc des
clients ci-dessus et des traces produites par ce serveur.

## Précautions

* Une création de zone modifie l'état de vrais lecteurs. Utiliser des
  appareils de test et libérer la zone avec `release` ou `CreateZone([])` à la
  fin de l'expérience.
* Les noms de service, adresses et identifiants réels ne doivent pas être
  recopiés dans les tests, la documentation ou les messages de commit.
* Le serveur ne prétend pas être un lecteur certifié : il répond aux méthodes
  média les plus courantes avec des valeurs plausibles, mais ne produit aucun
  flux audio et n'implémente pas les interfaces AllJoyn standard
  (`About`, `Config`, `Onboarding`, `Icon`).
