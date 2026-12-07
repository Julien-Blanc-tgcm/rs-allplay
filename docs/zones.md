# Gestion des zones AllPlay

Ce document décrit le protocole de zone observé entre un **meneur** et un
**esclave** AllPlay, au-dessus d'AllJoyn. Il distingue explicitement ce qui a
été observé sur un device réel de ce qui reste une hypothèse.

Les signatures citées proviennent de
[`introspection/port-1/net/allplay/MediaPlayer.xml`](../introspection/port-1/net/allplay/MediaPlayer.xml)
et ne doivent pas être modifiées pour faire passer du code.

## Acteurs et noms

Un lecteur AllPlay expose un endpoint média sur le port de session `1` :

- nom bien connu complet :
  `net.allplay.MediaPlayer.i<deviceId>.<instance>` ;
- alias `.quiet` du même nom ;
- objet `/net/allplay/MediaPlayer` portant les interfaces
  `net.allplay.MediaPlayer`, `net.allplay.ZoneManager`, `net.allplay.MCU` et
  `org.alljoyn.Control.Volume` ;
- objet `/About` (`org.alljoyn.About`) dans l'annonce.

Le **nom de base** `net.allplay.MediaPlayer.i<deviceId>` (sans `.instance`)
n'est pas possédé par le lecteur : `GetNameOwner` échoue sur cette forme, y
compris pour un vrai device. C'est pourtant cette forme que le meneur attend
dans la liste d'esclaves de `CreateZone`.

## Enchaînement observé

```text
esclave                                   meneur
   |                                         |
   |-- JoinSession(port 1, names=ALL_NAMES) ->|   lien de noms
   |<---------- AttachSessionWithNames -------|   import des noms
   |                                         |
   |<---------- JoinSession(port 2) ----------|   session de zone
   |<---------- SetZoneLead(zoneId, ip, q) ---|
   |<---------- JoinSession(port 1) ----------|   session de contrôle
   |<---------- GetPlayerInfo ----------------|
   |<---------- Properties.GetAll(Volume) ----|
   |<---------- OnZoneChanged (lien) ---------|
   |<---------- SlaveState (toutes les 5 s) --|
```

### 1. Le nom de l'esclave doit être importé chez le meneur

Le meneur ne peut joindre l'esclave que si le nom bien connu de celui-ci est
présent dans le service de noms de **son** bus. Sur un même LAN, la découverte
multicast suffit généralement. Dans la topologie de test (deux réseaux
distincts reliés par un routeur), une simple annonce `AdvertiseName` ne suffit
pas : le routeur du meneur n'ouvre pas forcément de lien vers le routeur de
l'esclave.

L'esclave ouvre donc une session vers le port `1` du meneur avec l'option de
session `names = ALL_NAMES` (valeur `0`, contre `3` = P2P par défaut). Le
routeur du meneur importe alors les noms du routeur de l'esclave via
`org.alljoyn.Daemon.AttachSessionWithNames`, et les noms deviennent résolubles
depuis le bus du meneur.

Cette session de lien reste ouverte et sert ensuite de canal de diffusion pour
certains signaux de zone (voir plus bas).

### 2. `CreateZone`

```xml
<method name="CreateZone">
  <arg name="slaves" type="as" direction="in"/>
  <arg name="zoneId" type="s" direction="out"/>
  <arg name="timestamp" type="i" direction="out"/>
  <arg name="slaves" type="a{si}" direction="out"/>
</method>
```

Appelé sur le meneur avec la liste des **noms de base** des esclaves.

- Esclave joignable : réponse en quelques centaines de millisecondes ; le
  dictionnaire `a{si}` associe le nom de base à une valeur entière non nulle.
- Esclave injoignable : réponse au bout d'environ **10 secondes**, avec la
  valeur `0` pour cet esclave.

Le meneur résout ensuite le nom complet de l'esclave à partir de son annonce
`About` (`DeviceId`), puis établit les sessions décrites ci-dessous.

### 3. `SetZoneLead`

```xml
<method name="SetZoneLead">
  <arg name="zoneId" type="s" direction="in"/>
  <arg name="timeServerIp" type="s" direction="in"/>
  <arg name="timeServerPort" type="q" direction="in"/>
  <arg name="timestamp" type="i" direction="out"/>
</method>
```

Le meneur joint le **port de session `2`** de l'esclave, puis envoie
`SetZoneLead` sur cette session. L'appel provient du nom unique du meneur
(`:…`), pas d'un contrôleur tiers : un appel reçu d'un autre expéditeur est
refusé (`Unknown sender`).

Juste après, le meneur joint aussi le **port `1`** de l'esclave et appelle :

- `GetPlayerInfo` sur la session du port `2` puis sur celle du port `1` ;
- `org.freedesktop.DBus.Properties.GetAll("org.alljoyn.Control.Volume")`.

### 4. Signaux émis par le meneur

| Signal | Session utilisée | Cadence observée |
| --- | --- | --- |
| `net.allplay.ZoneManager.OnZoneChanged` | session du lien `ALL_NAMES` | à la création / au changement |
| `net.allplay.ZoneManager.SlaveState` | session du port `2` | toutes les 5 s |
| `net.allplay.MediaPlayer.PlayStateChanged` | session du lien `ALL_NAMES` | sur changement |
| `net.allplay.MasterVolume.VolumeChanged` | session du lien `ALL_NAMES` | sur changement |
| `net.allplay.MasterVolume.LocalRatioChanged` | session du lien `ALL_NAMES` | sur changement |

`OnZoneChanged` porte les mêmes champs que `CreateZone` : identifiant de zone,
timestamp et dictionnaire des esclaves.

### 5. `About` et `DeviceId`

L'annonce `org.alljoyn.About.Announce` doit contenir le champ `DeviceId` dans
sa métadonnée `a{sv}`. C'est cette valeur qui permet au meneur de relier le nom
de base `net.allplay.MediaPlayer.i<deviceId>` au nom complet de l'esclave. Sans
`DeviceId`, le meneur ne contacte jamais l'esclave.

Le meneur ne prend en compte l'esclave qu'**après avoir traité une annonce
récente**. Une annonce émise avant que le lien de noms soit établi n'est pas
vue, et une annonce trop ancienne n'est pas utilisée au moment du `CreateZone` :
dans le scénario de zone (`--link`), le lecteur factice réémet donc l'annonce
toutes les 5 secondes. Un `CreateZone` lancé trop tôt renvoie une zone vide
(`a{si}` sans esclave) et n'appelle jamais l'esclave.

Cette réémission a un coût : chaque signal sessionless fait créer puis détruire
par le routeur de référence un nouveau nom `org.alljoyn.sl…`, ce qui produit des
`LostAdvertisedName`/`FoundAdvertisedName` en boucle chez les clients. En simple
découverte (sans `--link`), le lecteur n'émet donc l'annonce qu'une fois au
démarrage : les routeurs AllJoyn conservent les signaux sessionless et les
rejouent aux abonnés tardifs.

## Ce qui reste hypothétique

- La valeur entière de `a{si}` pour un esclave joignable n'a pas été
  identifiée : elle croît d'un essai à l'autre, mais sa sémantique (timestamp,
  identifiant de session côté meneur, etc.) reste inconnue.
- Le délai d'environ 10 secondes pour un esclave injoignable est interprété
  comme un délai d'expiration de jointure côté meneur ; le mécanisme exact
  (tentatives, temporisation) n'a pas été observé.
- Le rôle du port de session `3` n'est pas établi. Le device réel expose les
  mêmes objets sur `1`, `2` et `3` ; seul le port `2` a été vu utilisé pour
  `SetZoneLead`.
- Le meneur semble mettre en cache le nom unique de l'esclave. Après la
  disparition d'un lecteur, il peut réessayer longuement ce nom mort, ce qui
  retarde la prise en compte d'un nouveau lecteur. Ce comportement a été
  observé mais n'est pas expliqué.
- L'usage de la session du lien `ALL_NAMES` comme canal de diffusion des
  signaux de zone est constaté ; la raison (économiser une session, toucher
  tous les membres de la zone) reste une hypothèse.

## Reproduire l'observation

Avec un meneur réel joignable et un routeur AllJoyn local :

```sh
# 1. Lecteur factice : annonce About complète + lien ALL_NAMES vers le meneur
cargo run -p demo-server -- \
  --device-id <deviceId> --instance <instance> \
  --link net.allplay.MediaPlayer.i<meneurDeviceId>.<meneurInstance>

# 2. Depuis une console AllJoyn, créer la zone avec le nom de base de l'esclave
#    CreateZone(["net.allplay.MediaPlayer.i<deviceId>"])
```

Le lecteur factice doit alors recevoir, dans l'ordre :

1. `AcceptSession` sur le port `2`, puis `SessionJoined` ;
2. `SetZoneLead(zoneId, timeServerIp, timeServerPort)` sur cette session ;
3. `AcceptSession` sur le port `1`, puis `GetPlayerInfo` et
   `Properties.GetAll("org.alljoyn.Control.Volume")` ;
4. `OnZoneChanged`, `SlaveState` et les signaux de volume/lecture.

Sans le lien `ALL_NAMES`, le meneur résout le nom de l'esclave sur son propre
bus, échoue, et abandonne la session de zone sans envoyer `SetZoneLead`.

## Références

- [`introspection/port-1/net/allplay/MediaPlayer.xml`](../introspection/port-1/net/allplay/MediaPlayer.xml) :
  signatures de `CreateZone`, `SetZoneLead`, `OnZoneChanged`, `SlaveState`.
- [`crates/demo-server/`](../crates/demo-server/) : lecteur factice et traces
  utilisés pour ces observations.
- [`crates/demo-server/README.md`](../crates/demo-server/README.md) : options
  `--link`, `--join` et commandes de la console.
