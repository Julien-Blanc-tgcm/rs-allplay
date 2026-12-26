# Gestion des zones AllPlay

Ce document décrit le protocole de zone observé entre un **meneur** et un
**esclave** AllPlay, au-dessus d'AllJoyn. Il distingue explicitement ce qui a
été observé sur un device réel de ce qui reste une hypothèse.

Les signatures citées proviennent de
[`introspection/port-1/net/allplay/MediaPlayer.xml`](../introspection/port-1/net/allplay/MediaPlayer.xml)
et ne doivent pas être modifiées pour faire passer du code.

## Acteurs et noms

Un lecteur AllPlay expose un endpoint média sur le port de session `1` (le
device réel observé expose les mêmes objets sur les ports `1`, `2` et `3`) :

- nom bien connu complet :
  `net.allplay.MediaPlayer.i<deviceId>.<instance>` ;
- alias `.quiet` du même nom ;
- objet `/net/allplay/MediaPlayer` portant au minimum les interfaces
  `net.allplay.MediaPlayer`, `net.allplay.ZoneManager`, `net.allplay.MCU` et
  `org.alljoyn.Control.Volume` ; selon les lecteurs, `net.allplay.MasterVolume`,
  `net.allplay.InputSelector` et `net.allplay.Notification` peuvent s'y
  ajouter (relevé du 21/12 : quatre interfaces média sur un lecteur, sept sur
  un autre, plus `/net/allplay/MediaPlayer/Playlist` sur ce dernier) ;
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
   |<---------- Properties.GetAll(Volume) ----|   relevé antérieur, non reproduit au test 3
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

- Esclave joignable : dans les essais du 21/12, réponse en ~5,2 s (le meneur
  ouvre la session de zone environ 5 s après l'appel) ; le dictionnaire
  `a{si}` associe le nom de base à la valeur renvoyée par le `SetZoneLead` de
  l'esclave. Un relevé antérieur indiquait une réponse en moins de deux
  secondes.
- Échec : si un esclave renvoie `-1` ou reste injoignable, toute la zone est
  annulée. Le meneur ferme les sessions de zone de tous les membres, émet
  `OnZoneChanged` avec une carte vide et renvoie `-1` pour **tous** les
  esclaves de `a{si}`, même ceux qui avaient réussi ; l'identifiant de zone
  final diffère alors de celui envoyé à `SetZoneLead`. Un esclave injoignable
  porte la durée totale à environ 10 s (voir « Sessions et erreurs »).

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
- `org.freedesktop.DBus.Properties.GetAll("org.alljoyn.Control.Volume")`
  dans un relevé antérieur avec deux lecteurs réels. Ce `GetAll` n'a pas été
  reproduit au test 3 du 21/12, ni avec un esclave factice face à un meneur
  réel, ni avec un meneur factice face à un vrai esclave (voir « Signaux de
  volume » ci-dessous).

Le port `3` n'intervient pas dans cette séquence de création de zone : un
esclave factice limité au port `3` échoue (`CreateZone = -1`, sans session
reçue sur le port `3`), tandis qu'un esclave limité au port `2` suffit pour
`SetZoneLead`, `OnZoneChanged` et les deux `GetPlayerInfo` (voir
[`docs/tests.md`](tests.md), test 4). Son rôle éventuel reste inconnu.

### 4. Signaux émis par le meneur

| Signal | Session utilisée | Cadence observée |
| --- | --- | --- |
| `net.allplay.ZoneManager.OnZoneChanged` | session du lien `ALL_NAMES` | à la création / au changement |
| `net.allplay.ZoneManager.SlaveState` | session du port `2` | toutes les 5 s |
| `net.allplay.MediaPlayer.PlayStateChanged` | session du lien `ALL_NAMES` | sur changement |
| `net.allplay.MasterVolume.VolumeChanged` | session du lien `ALL_NAMES` | sur changement (relevé antérieur) |
| `net.allplay.MasterVolume.LocalRatioChanged` | session du lien `ALL_NAMES` | sur changement (relevé antérieur) |

`OnZoneChanged` porte les mêmes champs que `CreateZone` : identifiant de zone,
timestamp et dictionnaire des esclaves.

Ces lignes proviennent d'un relevé antérieur avec deux lecteurs réels. Au test
3 du 21/12, le meneur réel disponible n'a émis aucun signal
`net.allplay.MasterVolume.*` ni aucun signal de volume vers la session de zone
d'un esclave factice ; ses seuls signaux de volume observés étaient
`org.alljoyn.Control.Volume.VolumeChanged` / `MuteChanged`, émis sur la session
ouverte par le client abonné à ses propres changements de volume. Les signaux
émis par un meneur factice vers un esclave réel ont été reçus au niveau session
mais sans effet observable. Voir [`docs/tests.md`](tests.md), test 3.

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

## Synchronisation temporelle UDP et lecture en esclave

Les relevés ci-dessous combinent des observations du 18/12/2026 et de nouveaux
essais du 20/12/2026 avec deux lecteurs réels sur un même réseau. Les zones et
les instances de service des lecteurs peuvent changer d'un essai à l'autre :
toute campagne doit commencer par une découverte fraîche et réinterroger les
noms courants.

### Faits observés sur les signaux et la lecture (18/12)

- Un meneur réel émet `net.allplay.ZoneManager.SlaveState` environ toutes les
  5 s sur la session ouverte vers le port `2` de l'esclave. Exemple de
   transition observée : `STOPPED` → `PLAY_SYNCHRONIZING` → `PLAYING`, avec
  une valeur d'horodatage qui augmente de `1` à chaque transition.
- Les champs du signal sont, dans l'ordre de la signature `isstts` : un entier
  32 bits, l'état, l'URL de playlist, puis deux entiers 64 bits et une chaîne.
  Les deux entiers 64 bits valent `0` en `PLAY_SYNCHRONIZING`. En `PLAYING` et
  en `STOPPED`, le premier (interprété provisoirement comme `startTime`) vaut
  une valeur de l'ordre de `3,87e8` (unité probable : ms) ; le second
  (interprété provisoirement comme la position) vaut `0`, sauf un cas `PAUSED`
  observé à `2440`.
- Un signal `SlaveState` `PLAYING` émis sur la session de l'esclave déclenche
  immédiatement, côté lecteur réel esclave :
  1. un appel `org.freedesktop.DBus.Properties.Get` sur
     `net.allplay.MediaPlayer`, propriété `PlayState` ;
  2. des requêtes HTTP vers l'URL fournie, avec
     `User-Agent: Lavf54.29.104` et `Range: bytes=0-`.
- La playlist acceptée dans nos essais avait la forme suivante :
  `#EXTM3U`, `#EXT-X-VERSION:3`, `#EXT-X-PLAYLIST-TYPE:ALLPLAY`,
  `#EXT-X-TARGETDURATION`, `#EXT-X-MEDIA-SEQUENCE`, puis des blocs
  `#EXT-X-TIMESTAMP` / `#EXTINF` / `segment/N.flac`. Le lecteur interroge la
  playlist environ toutes les 2,5 s et télécharge les segments référencés.
- Avec des segments FLAC valides et complets, l'état de lecture a atteint
  `PLAYING` ; avec un segment tronqué, il est resté en `BUFFERING`. Avec une
  playlist statique de 5 segments, un essai a atteint `BUFFERING` puis est
  revenu à `STOPPED` sans renouvellement de playlist. Les conditions exactes
  pour rester `PLAYING` restent à établir.

### Requêtes UDP observées sur le port fourni par `SetZoneLead`

Le port annoncé dans `SetZoneLead` (`timeServerPort`, `11123` dans nos essais)
reçoit des requêtes UDP de 8 octets émises par l'esclave. Deux préfixes ont été
observés, tous deux suivis d'un jeton `u32` en big-endian :

- `T2ME` (hexadécimal `54 32 4d 45`) : capturé le 18/12 depuis un esclave réel.
  La réponse observée fait 38 octets : écho du jeton `[0..4]`, compteur local
  `A` `u64` big-endian en microsecondes `[4..12]`, 17 octets ASCII `[12..29]`
  ressemblant à une adresse MAC textuelle, un octet NUL en `[29]`, puis un
  compteur `B` `u64` big-endian en microsecondes `[30..38]`. `A` avance
  d'environ `1e6` par seconde et diffère entre les deux lecteurs ; `B` est
  partagé par les deux lecteurs à quelques millisecondes près et vaut environ
  `3,8e12` µs. Les deux lecteurs réels répondent encore à `T2ME` le 20/12.
- `TIME` (hexadécimal `54 49 4d 45`) : émis le 20/12 par un esclave réel
  pendant `SetZoneLead`. La réponse observée fait 12 octets : écho du jeton
  `[0..4]`, puis une valeur `u64` big-endian `[4..12]` en millisecondes. Sur
  les deux lecteurs testés, cette valeur correspond à `A / 1000` du même
  lecteur (même horloge locale, à l'arrondi près). Les deux lecteurs réels
  répondent aux deux préfixes `T2ME` et `TIME` sur le port `11123`.
- Un même lecteur (même `deviceId`, instance de service différente) a émis
  `T2ME` le 18/12 et `TIME` le 20/12. Le 20/12, il a d'abord émis `TIME` dans
  les cas « lecteur arrêté » et « lecteur déjà `PLAYING` » avant un cycle
  d'alimentation, puis `T2ME` dans le cas « lecteur arrêté recevant un
  `SlaveState` `PLAYING` » après ce cycle. Lors des essais de validation
  ultérieurs, sur le même lecteur arrêté et sans changement de scénario, il a
  alterné entre `TIME` et `T2ME` d'un `SetZoneLead` à l'autre. Le choix entre
  ces deux requêtes reste donc inexpliqué : ni le scénario ni le seul
  redémarrage ne suffisent à l'expliquer. Le test 5 du 22/12 a confirmé que le
  choix est fait à chaque `SetZoneLead` et que l'esclave répète la même forme
  sans basculer vers l'autre en cas de non-réponse.

### Essai du 20/12 : déclencheur de la synchronisation UDP

Montage : un meneur factice (`demo-server`) annonce son IP et son port de
serveur de temps dans `SetZoneLead`, et un répondeur Python écoute le port UDP
`11123` et renvoie l'écho du jeton avec une horloge locale en ms pour `TIME`
(ou le format `T2ME` s'il est reçu). Un lecteur réel est utilisé comme
esclave.

| Cas | Comportement observé |
| --- | --- |
| Lecteur arrêté, aucune réponse UDP | Dès `SetZoneLead`, l'esclave envoie des requêtes `TIME` toutes les ~1 s (jeton incrémenté). Sans réponse, `SetZoneLead` renvoie `-1` après ~50,1 s, puis les requêtes cessent. `PlayState` reste `STOPPED`, aucune requête HTTP. |
| Lecteur arrêté, réponses UDP valides | Premières requêtes ~10 ms après l'appel (3 requêtes en ~42 ms) ; `SetZoneLead` renvoie `timestamp 153` en ~54 ms. L'esclave continue ensuite à interroger le serveur de temps : rafales d'environ 10 requêtes espacées de ~11,3 ms, séparées par des pauses de ~501 ms (parfois 1 à 6 requêtes par rafale), pendant toute la durée d'écoute (>36 s). Aucun `SlaveState` n'a été émis et `PlayState` reste `STOPPED`. `GetPlayerInfo` de l'esclave montre la zone du meneur factice, `timestamp: 153` et le nom du meneur factice. Après arrêt du répondeur (zone factice toujours adoptée), les requêtes suivantes sont espacées de ~100 ms, et non de 1 s. |
| Lecteur déjà `PLAYING` dans une zone réelle | Zone réelle créée par le second lecteur (meneur) avec le premier comme esclave : `CreateZone` renvoie un timestamp de zone `10` et `154` pour l'esclave ; après `Resume`, les deux lecteurs sont `PLAYING` (~6,6 s et ~6,8 s de position). Un meneur factice envoie alors `SetZoneLead` avec le répondeur UDP valide : les requêtes `TIME` démarrent aussitôt (~10 ms après l'appel), avec le même motif de rafales (~10 requêtes à ~11-14 ms, pauses ~501 ms ; 306 requêtes en ~21 s). `SetZoneLead` n'a toujours pas répondu ~77 s après l'appel, quand le meneur factice a été arrêté. |
| Lecteur arrêté, `SlaveState` `PLAYING` reçu (après cycle d'alimentation) | Zone factice créée par `demo-server` avec le lecteur arrêté comme esclave. Les requêtes `T2ME` (et non `TIME`) démarrent dès `SetZoneLead` ; `SetZoneLead` renvoie `timestamp 1` en ~162 ms. Sur 30 s : 434 requêtes, rafales de 10 requêtes espacées de ~11,5 ms, pauses de ~502 ms. Environ 1,9 s après `SetZoneLead`, le meneur factice émet `SlaveState` `PLAYING` (timestamp `1`, `startTime` `888000000`, position `0`, playlist locale). L'esclave appelle aussitôt `Properties.Get` sur `PlayState`, puis télécharge la playlist et les 5 segments FLAC, avec un polling de la playlist toutes les ~2,5 s. Aucune rotation du service média n'a été observée. L'état `PlayState` n'a pas été relevé pendant la fenêtre de lecture ; après arrêt et `Release`, l'esclave était `STOPPED` avec un service stable. |

Dans le cas « lecteur déjà `PLAYING` », un incident supplémentaire est apparu :
environ 23 s après l'appel `SetZoneLead`, le service média AllJoyn de
l'esclave a disparu (`LostAdvertisedName`), s'est réannoncé ~9 s plus tard
sous un nouveau suffixe d'instance, puis a disparu de nouveau ~23 s après.
Ensuite son nom d'instance a tourné toutes les ~3 à 11 s pendant plus de
7 minutes, les appels `JoinSession`/`GetPlayerInfo` expirant. Ce phénomène
n'a pas été observé dans les cas « lecteur arrêté » ni lors de la création
de la zone réelle. Hypothèse à confirmer : changer de meneur ou réinitialiser
la synchronisation temporelle pendant une lecture active ferait planter ou
redémarrer le processus média de l'esclave. Le lecteur est resté
indisponible côté AllJoyn au dernier contrôle ; un cycle d'alimentation
physique a ensuite rétabli l'esclave (service média stable). Le meneur réel et
`PlayState` de celui-ci ont été arrêtés proprement (`STOPPED`) après l'essai.

Le troisième cas (« lecteur arrêté recevant un `SlaveState` `PLAYING` ») a été
exécuté le 20/12 après ce cycle d'alimentation, avec le volume des deux
lecteurs réglé à `0` avant la lecture. Le service média de l'esclave est resté
stable pendant et après l'essai.

### Validation des réponses UDP (20/12)

Essais complémentaires sur le lecteur arrêté avec meneur factice. Le même
lecteur a émis tantôt `TIME`, tantôt `T2ME` lors de `SetZoneLead` successifs,
sans corrélation identifiée avec le scénario : le répondeur doit donc gérer
les deux formats. Dans tous ces essais, le service média est resté stable.

Pour `TIME` (réponse attendue : jeton `u32` + horloge `u64` en ms, 12 octets) :

- jeton non répété, réponse de 4 octets, de 16 octets ou de 38 octets
  (`T2ME`) : refus. En cours de session, l'esclave passe de rafales de 10
  requêtes espacées de ~11,5 ms suivies de ~500 ms de silence à des rafales
  de 50 requêtes espacées de ~0,8 à 1,2 ms suivies de ~500 ms de silence.
  Lors de la poignée de main initiale, 50 requêtes rapides sont émises puis
  `SetZoneLead` renvoie `-1` et les requêtes cessent.
- horloge mise à `0` ou décalée de `+10 000 000` ms : acceptée, au démarrage
  comme en cours de session (rafales normales de 10 requêtes).
- absence totale de réponse en cours de session : cadence d'environ 100 ms
  par requête.

Pour `T2ME` (réponse attendue : jeton `u32` + `A` `u64` + 18 octets ASCII/NUL
+ `B` `u64`, 38 octets) :

- jeton non répété, réponse de 30 octets ou réponse au format `TIME` de
  12 octets : refus, même passage à des rafales de 50 requêtes rapides ; à la
  poignée de main initiale, 50 requêtes en ~0,2 s puis `SetZoneLead` renvoie
  `-1` et les requêtes cessent.
- `A = 0`, `B = 0`, champ ASCII remplacé par une autre valeur de même taille
  ou octet NUL remplacé par un autre caractère : acceptés au démarrage comme
  en cours de session. Les champs numériques et le contenu ASCII ne sont donc
  pas validés dans ces essais ; seuls l'écho du jeton et la taille/format de
  la réponse le sont.

La valeur retournée par `SetZoneLead` en cas de succès suit le compteur de
timestamp local du lecteur : elle augmente de `1` à chaque changement de zone
réussi (par exemple `1` puis `2` après libération, `3` puis `4`, etc., avec
remise à zéro au redémarrage). En cas d'échec, elle vaut `-1` sans
incrémenter le compteur. Le délai d'échec dépend du cas : ~50 s sans aucune
réponse UDP, mais ~0,2 s après 50 requêtes rapides lorsque le jeton est
invalide.

### `SlaveState` `PLAYING` sur lecteur arrêté (20/12)

Essai complémentaire avec meneur factice, lecteur arrêté, volume réglé à `0`
et playlist locale statique de 5 segments FLAC. L'échange UDP utilise `T2ME`
dans cet essai ; `SetZoneLead` renvoie le timestamp `27` en ~240 ms, puis la
libération renvoie `28`, ce qui confirme le compteur local.

- Avant `SlaveState`, `PlayState` est `STOPPED` avec des champs de média
  hérités d'un essai antérieur (`position_ms` non nulle, `current_index` à
  `-1`, `media_items` vide).
- Après `SlaveState` `PLAYING` (timestamp `1`, `startTime` `888000000`,
  position `0`, playlist locale), `PlayState` est relevé `PLAYING` dès
  ~0,2 s, puis `BUFFERING` à ~2,1 s. Après le signal, `position_ms` reste
  constant à `2 845 012` et les champs de format ne changent pas ;
  `current_index` reste `-1` et `media_items` reste vide.
- Le lecteur télécharge la playlist et les 5 segments, puis interroge la
  playlist toutes les ~2,5 s. Avec cette playlist statique non renouvelée, il
  reste en `BUFFERING` au moins jusqu'à l'émission suivante (pas de retour
  automatique à `STOPPED` observé dans la fenêtre de 10 s).
- Un `SlaveState` `STOPPED` ramène `PlayState` à `STOPPED` ; après libération,
  la position et les champs de format sont remis à `0`. Le service média est
  resté stable.
- La position `2 845 012` de cet essai s'explique par
  `horloge du meneur (~890 845 012 ms) - startTime (888 000 000 ms)` ; elle
  dépassait la durée de la playlist, ce qui explique le `BUFFERING` précoce.
  Les essais systématiques ci-dessous confirment cette relation pour un
  `startTime` non nul.

### Campagne du 20/12 : champs de `SlaveState` et playlist

Montage : `demo-server` en meneur factice, un lecteur réel arrêté en esclave,
volume `0`, serveur HTTP local et répondeur UDP à horloge unifiée. Chaque cas
crée une zone factice neuve, envoie un `SlaveState` puis relève `PlayState`
toutes les 100 ms. La playlist de référence contient cinq segments FLAC
réellement longs de 4,911022 s, avec `#EXT-X-PLAYLIST-TYPE:ALLPLAY`,
`#EXT-X-TARGETDURATION:5`, `#EXT-X-MEDIA-SEQUENCE:0` et des
`#EXT-X-TIMESTAMP` croissants. Sauf mention contraire, `SetZoneLead` réussit,
le lecteur télécharge la playlist et les cinq segments, et le service média
reste stable.

#### Position, `startTime` et `currentPosition`

Le champ `startTime` de `SlaveState` est exprimé dans l'horloge du meneur, en
millisecondes, et `PlayState.position_ms` vaut approximativement
`horloge courante du meneur - startTime`. Les essais avec un `startTime` non
nul le confirment :

| `startTime` envoyé | Position initiale observée | Passage en `BUFFERING` |
| --- | --- | --- |
| horloge courante | ~0,1 à 0,2 s | ~6,2 s, position 4911 ms |
| horloge - 100 ms | ~0,1 s | ~6,1 s, position 4911 ms |
| horloge - 2000 ms | ~2,0 s | ~4,2 s, position 4911 ms |
| horloge - 4911 ms | ~4,9 s | ~2,4 s, position figée à 4925 ms |
| horloge - 10 000 ms | ~10,0 s | ~2,3 s, position figée à 10 011 ms |

La position croît ensuite approximativement au rythme de l'horloge. Avec un
`startTime` proche de l'horloge, elle atteint 4911 ms (fin du premier segment)
au bout d'environ 5,8 s de lecture, puis `PlayState` passe en `BUFFERING` et y
reste tant qu'aucun nouveau segment n'est disponible ou qu'aucun `STOPPED`
n'est reçu. Un `startTime` déjà ancien place donc la lecture au-delà de la fin
du premier segment et provoque un `BUFFERING` presque immédiat.

`currentPosition` n'est pas utilisé comme position initiale en `PLAYING` :
`currentPosition = 2000` avec un `startTime` courant donne une position
initiale d'environ 0,1 s, comme sans `currentPosition`. En revanche, un
`PAUSED` envoyé comme premier état avec `currentPosition = 2440` reflète cette
valeur dans `PlayState.position_ms`, conservée après le `STOPPED`. Le test 6 a
montré qu'un `PAUSED` reçu pendant une lecture en cours ignore
`currentPosition = 2000` et fige la position courante (environ 2,7 s) ; la
différence entre ces deux situations reste à préciser.

Avec `startTime = 0`, la position démarre près de 0,1 s, croît jusqu'à environ
4,9 s, revient à 0 puis repart à la hausse ; aucun `BUFFERING` n'a été observé
avant le `STOPPED`. `currentPosition = 2000` avec `startTime = 0` ne change
rien. Le test 6 du 22/12, avec un relevé plus fin, a montré que la première
réponse `PLAYING` contient brièvement une position égale à `horloge - 0`
(environ `1,05×10^9 ms`), puis retombe près de 0 : `startTime = 0` est donc
une échéance absolue (époque 0), et non l'absence d'échéance. La raison pour
laquelle la lecture enchaîne ensuite les segments sans `BUFFERING`,
contrairement aux `startTime` non nuls, reste inexpliquée.

#### Transitions et signaux

- `PLAY_SYNCHRONIZING` (timestamp 1, `startTime = 0`) : `BUFFERING` à ~0,4 s
  avec position 0 ; un `SlaveState PLAYING` ultérieur (timestamp 2,
  `startTime` aligné) déclenche `PLAYING` à ~3,3 s avec position ~0,1 s, puis
  `BUFFERING` à ~9,2 s.
- `PLAYING` puis `STOPPED` avec le **même** timestamp (5 puis 5) : le
  `STOPPED` n'est pas appliqué ; le lecteur reste en `BUFFERING`.
- `PLAYING` (timestamp 10) puis `STOPPED` avec un timestamp **inférieur** (9) :
  le `STOPPED` n'est pas appliqué ; le lecteur reste en `BUFFERING`.
- `STOPPED` avec un timestamp supérieur (2 après 1) : appliqué, retour à
  `STOPPED`.
- `PLAYING` répété avec le **même** `startTime` (timestamps 1, 2, 3) : le
  lecteur passe en `BUFFERING` à ~6,3 s et y reste jusqu'au `STOPPED`
  (confirmé au test 6 : la position continue sans réinitialisation).
- `PLAYING` répété avec un **nouveau** `startTime` toutes les 4,5 s : le
  lecteur reste `PLAYING` jusqu'au `STOPPED`, avec une position qui oscille
  autour de 4,5 s ; aucun `BUFFERING` observé. Le test 6 (répétitions à 2,5 s
  et 5,0 s) a précisé le phénomène : la position se fige/oscille autour de
  ~2,5 s pendant ~5 s après la première répétition, puis reprend en suivant
  le dernier `startTime`, sans `BUFFERING`. La raison exacte n'est pas
  établie.

#### URL et états invalides

- URL renvoyant `404` : le lecteur appelle bien `Properties.Get PlayState`
  puis émet deux requêtes `GET` vers l'URL, toutes deux en `404` ; `PlayState`
  reste `STOPPED`, sans passage par `PLAYING` ni `BUFFERING`.
- URL non joignable (plage de documentation `192.0.2.1:9`) : aucune requête
  HTTP n'atteint le serveur local ; `PlayState` reste `STOPPED`.
- État inconnu (`FOO`) : `Properties.Get PlayState` est appelé, mais aucune
  requête HTTP n'est émise et `PlayState` reste `STOPPED`.
- Champ `nextStream` renseigné : aucune requête vers cette URL n'a été
  observée ; seul le champ URL principal est utilisé. Le test 4 du 22/12 a
  confirmé ce constat en `STOPPED`, `PAUSED`, `PLAY_SYNCHRONIZING` et
  `PLAYING`, y compris avec une URL principale en `404`, une playlist vide
  avec `ENDLIST` ou un segment en `404` : aucune requête `GET` vers
  `nextStream` n'est émise. En revanche, dès que l'état n'est pas `STOPPED`,
  le lecteur interroge `Properties.Get PlayState` et tente l'URL principale
  même lorsqu'elle répond `404`.

#### Playlist, segments et renouvellement

- `#EXT-X-ENDLIST` : le lecteur joue le premier segment puis revient
  automatiquement à `STOPPED` à ~5,0 s, avec une position de 4678 ms, avant
  même le signal `STOPPED`.
- Playlist statique d'un seul segment : `PLAYING` puis `BUFFERING` à ~5,3 s,
  position 3970 ms ; il n'y a plus de segment à jouer.
- Playlist statique de cinq ou dix segments : tous les segments sont
  téléchargés, mais la lecture s'arrête au premier et passe en `BUFFERING` à
  ~6,2 s avec une position de 4911 ms. Le nombre de segments suivant ne
  suffit donc pas à maintenir `PLAYING`.
- Fenêtre glissante renouvelée à 2,0 / 4,5 / 7,0 / 9,5 s : `PLAYING` ~0,4 s,
  `BUFFERING` ~6,2 s, `PLAYING` ~7,0 s, `BUFFERING` ~9,2 s, `PLAYING` ~10,3 s,
  puis `STOPPED` ~11,8 s. Les segments 5 à 8 sont téléchargés au fur et à
  mesure ; la playlist est interrogée toutes les ~2,5 s, avec des requêtes
  supplémentaires après chaque mise à jour.
- `EXT-X-TIMESTAMP` en valeurs relatives, absolues en secondes, absolues en
  millisecondes, toutes à zéro, non monotones ou absent : aucun effet
  observable sur la lecture dans ces essais ; le comportement reste
  `PLAYING` puis `BUFFERING` à ~6,2 s avec position 4911 ms.
- `EXT-X-MEDIA-SEQUENCE:100` : aucun effet observable.
- `EXTINF` à 2 s ou 10 s (avec `TARGETDURATION` à 5 ou 10) : le déroulement
  de lecture reste inchangé et suit la durée réelle des segments FLAC
  (4,911 s), pas la valeur `EXTINF`.
- `TARGETDURATION` contrôle en revanche l'intervalle de polling de la
  playlist : environ 1 s pour `TARGETDURATION:2`, 2,5 s pour `5`, 5 s pour
  `10`. Dans les trois cas, une requête supplémentaire arrive ~1,5 s après la
  première, puis la cadence périodique s'applique.
- Un cas isolé avec `#EXT-X-PLAYLIST-TYPE:VOD` a téléchargé uniquement les
  segments 2, 3 et 4, tout en démarrant `PLAYING` à ~0,1 s et en passant
  `BUFFERING` à ~6,2 s ; ce comportement n'a pas été reproduit ni expliqué.

Enfin, sur l'ensemble de la campagne, `SetZoneLead` a réussi à chaque cas et
le timestamp retourné a suivi le compteur local du lecteur. Les requêtes UDP
`TIME` et `T2ME` ont alterné d'un cas à l'autre, sans corrélation avec le
scénario, et le service média est resté stable.

### Meneur réel face à un esclave factice (20/12)

Essai inverse : `demo-server` sert d'esclave factice à un lecteur réel arrêté,
avec un lien `ALL_NAMES` vers le meneur. La commande `join` appelle
`CreateZone([nom de base du lecteur factice])` sur le meneur. Les adresses
réelles sont remplacées ici par des valeurs de documentation.

Déroulement observé :

1. `CreateZone` revient en moins de deux secondes avec une nouvelle zone, un
   timestamp de zone `12` et un dictionnaire
   `{nom de base du lecteur factice: -1786863202}`. La valeur associée à
   l'esclave est donc un entier signé, ici négatif, et non le timestamp de
   zone. Elle a été identifiée depuis comme la valeur renvoyée par le
   `SetZoneLead` de l'esclave (voir ci-dessous).
2. Le meneur ouvre aussitôt une session sur le port `2` du lecteur factice et
   envoie `SetZoneLead(zone, "192.0.2.102", 11123)`. L'IP annoncée est celle
   du meneur lui-même ; le port `11123` est le même que dans les essais
   précédents.
3. `OnZoneChanged(zone, 12, {esclave: -1786863202})` est émis sur la session
   de lien et sur la session de zone. `GetPlayerInfo` est appelé deux fois sur
   la session du port `2`.
4. Le meneur émet immédiatement un `SlaveState` `STOPPED`, puis un toutes les
   ~5 s. Le timestamp du signal reste constant, de l'ordre de `9,1e8` (horloge
   propre du meneur, très supérieure au timestamp de zone `12`). L'URL fournie
   est une playlist locale du meneur (`http://192.0.2.102:8086/<jeton>/playlist.m3u8`),
   `startTime` est de l'ordre de `5,9e8` ms, `currentPosition` vaut `0` et
   `nextStream` est vide. Le meneur envoie donc une URL de playlist même à
   l'arrêt.
5. Aucun `Properties.GetAll("org.alljoyn.Control.Volume")` n'a été observé
   dans cet essai, contrairement aux relevés antérieurs avec deux lecteurs
   réels.
6. Après `release`, le lecteur factice appelle `CreateZone([])` sur le meneur :
   nouvelle zone, timestamp `13`, dictionnaire vide. Le meneur est revenu à
   `STOPPED`, son volume est resté inchangé et son service média est resté
   stable.

### Valeur de `a{si}` : retour de `SetZoneLead` (21/12)

Essai dédié : avec un meneur réel arrêté et un `demo-server` comme esclave
factice, la valeur renvoyée par le handler `SetZoneLead` du `demo-server` a été
forcée successivement à `12345`, `-42`, `2000000000`, `-1`, `0` puis l'horloge
courante (`zone-lead-return`).

- Pour chaque valeur différente de `-1`, le `a{si}` de `OnZoneChanged` et de la
  réponse `CreateZone` recopie exactement la valeur renvoyée par
  `SetZoneLead` : entier `i32` signé, sans transformation, `0` compris.
- Avec `-1`, le meneur ferme la session de zone du port `2` environ 30 ms
  après, émet `OnZoneChanged` avec une carte vide (l'esclave est exclu) et
  renvoie quand même `{esclave: -1}` dans la réponse `CreateZone`. Dans ce cas,
  l'identifiant de zone passé à `SetZoneLead` diffère de celui annoncé dans
  `OnZoneChanged`.
- La valeur observée le 20/12 (`-1786863202`) était donc l'horloge en
  millisecondes Unix du `demo-server`, tronquée en `i32`.
- Le timestamp propre du meneur augmente de `1` à chaque `CreateZone` (`join`
  comme `release`) et reste indépendant de `a{si}`.

Le déroulé et les mesures figurent dans [`docs/tests.md`](tests.md), test 1.

### Sessions et erreurs (21/12)

Essais avec un meneur réel arrêté et des `demo-server` comme esclaves, sans
lecture audio (détail et mesures dans [`docs/tests.md`](tests.md), test 2).

- **Disparition brutale** (`kill -9` d'un esclave en cours de zone) : le
  meneur conserve la zone, son timestamp et le `a{si}` d'origine au moins
  30 s ; aucune éviction ni `OnZoneChanged` n'est observé.
- **Relance** : avec le même suffixe d'instance de service, le meneur rouvre
  une session sur le port `2` de l'esclave après ~9 s et reprend les
  `SlaveState` toutes les ~5 s, sans renvoyer `SetZoneLead`, sans appeler
  `GetPlayerInfo` et sans modifier `a{si}`. Avec un autre suffixe d'instance,
  aucune tentative n'est observée pendant 30 s.
- **Échec partiel** : avec deux esclaves dont un seul répond `-1`, le meneur
  ferme les sessions de zone des deux, émet `OnZoneChanged` vide et renvoie
  `-1` pour les deux. Un esclave injoignable parmi deux produit le même
  résultat après ~10 s au total : le meneur contacte l'esclave joignable vers
  5 s, puis abandonne environ 5 s plus tard.
- Dans tous les cas d'échec, l'identifiant de zone passé à `SetZoneLead`
  diffère de l'identifiant final ; le timestamp de zone est tout de même
  incrémenté. Un `join` explicite sur un esclave déjà membre crée une nouvelle
  zone qui remplace l'ancienne.

### Signaux de volume (21/12)

Essais sans lecture audio, dans les deux sens, avec un `demo-server` comme
esclave factice face à un meneur réel puis comme meneur factice face à un vrai
esclave (détail et mesures dans [`docs/tests.md`](tests.md), test 3).

- **Meneur réel vers esclave factice** : pendant `CreateZone`, les
  `SlaveState` et `release`, aucun `Properties.GetAll` / `Properties.Get` de
  volume et aucun signal de volume vers la session de zone. Une annonce
  temporaire de `net.allplay.MasterVolume` par l'esclave factice ne change
  rien.
- Les variations de volume du meneur réel lui-même émettent
  `org.alljoyn.Control.Volume.VolumeChanged` et `MuteChanged` sur la session
  ouverte par le client abonné, pas vers la session de zone d'un esclave.
- **Meneur factice vers esclave réel** : les signaux
  `org.alljoyn.Control.Volume.VolumeChanged`, `MuteChanged`,
  `EnabledChanged`, ainsi que `net.allplay.MasterVolume.VolumeChanged`,
  `LocalRatioChanged`, `MuteChanged` et `EnabledChanged`, sont reçus au niveau
  session mais ne modifient ni le volume, ni le muet, ni l'état de lecture, ni
  la zone de l'esclave réel.
- Les deux lecteurs réels n'annoncent pas les mêmes interfaces : le meneur
  disponible annonce quatre interfaces média, l'esclave sept (dont
  `net.allplay.MasterVolume`). Le volume n'est donc pas établi comme contrat
  de zone ; son éventuel rôle pendant une lecture réelle reste à tester.

### Horloge, `TIME`/`T2ME` et `startTime` (22/12)

Essais détaillés dans [`docs/tests.md`](tests.md), test 5, avec une lecture
réelle à volume `0` pour la corrélation et un meneur factice pour la réponse
sélective du répondeur UDP.

- **Champs et échelles** : `TIME` renvoie l'horloge locale du lecteur en
  millisecondes, égale à `A / 1000` de `T2ME` (à la latence de mesure près).
  `T2ME` renvoie `A` en microsecondes (horloge locale), un champ ASCII de
  17 octets ressemblant à une adresse MAC suivi d'un NUL, puis `B` en
  microsecondes. `B` est une horloge commune aux deux lecteurs (écart de
  quelques millisecondes entre eux, avance au rythme du temps réel), alors que
  `A` et `TIME` présentent un décalage constant entre les deux lecteurs
  (`≈ 594 741 162 ms` mesuré). Le champ ASCII est identique sur les deux
  lecteurs ; son rôle reste inconnu.
- **Choix `TIME`/`T2ME`** : le choix est fait à chaque `SetZoneLead` et peut
  changer d'un appel à l'autre sur un même lecteur arrêté. Pendant toute la
  poignée de main, l'esclave n'émet qu'une seule forme ; en cas de non-réponse,
  il répète la même forme toutes les ~`1 s` et ne bascule pas vers l'autre. Une
  réponse valide conduit à une rafale d'environ 10 requêtes espacées de
  ~`12 ms`, puis `SetZoneLead` répond en ~`0,25` à `0,30 s` et d'autres rafales
  continuent autour et après ce retour (environ 30 requêtes en ~`1 s`). Sans
  aucune réponse, 50 requêtes sont émises en ~`49 s` puis `SetZoneLead` échoue
  en `-1` après ~`50 s`.
- **`startTime` et position** : `startTime` est exprimé dans l'horloge locale
  du meneur en millisecondes et se situe environ `0,33 s` après l'émission du
  `SlaveState PLAYING`. La position des deux lecteurs suit
  `horloge du meneur - startTime` : l'esclave convertit l'échéance dans son
  horloge locale avec le décalage constant entre les deux horloges. Les écarts
  résiduels observés (~`60 ms`) sont du même ordre que la latence des relevés.
  `currentPosition` reste `0` dans les `SlaveState PLAYING` et `STOPPED`
  conserve le dernier `startTime`.
- **Incident observé** : dans deux cycles où `TIME` restait sans réponse
  pendant ~`50 s`, le nom unique du service média de l'esclave a changé, la
  session `SetZoneLead` a été perdue pendant l'attente et l'appel a échoué vers
  `58 s` ; ce n'a pas été observé dans le cycle équivalent où `T2ME` restait
  sans réponse. La cause n'est pas établie.

### Position, reprise et répétition de `PLAYING` (22/12)

Essais détaillés dans [`docs/tests.md`](tests.md), test 6, avec le meneur
factice et l'esclave réel en lecture réelle à volume `0` (playlist statique de
cinq segments FLAC de `4,911022 s`).

- **`startTime = 0`** : la première réponse `PLAYING` (vers ~`0,17 s`) donne
  une position transitoire égale à l'horloge courante (`horloge - 0`, environ
  `1,05×10^9 ms`), puis la position retombe près de 0 au relevé suivant
  (~`0,31 s`). Elle progresse ensuite à ~`1 s/s`, repasse de `4718` à `0` vers
  ~`4,97 s` (fin du premier segment) et continue sur le segment suivant **sans
  `BUFFERING`**. `startTime = 0` est donc une échéance absolue (époque 0), pas
  une absence d'échéance.
- **`startTime` non nul** : la position suit `horloge du meneur - startTime` à
  quelques millisecondes près après le démarrage. Un `startTime` futur
  (horloge + `2 s`) laisse le lecteur en `PLAYING` avec une position maintenue
  à `0` jusqu'à l'échéance, puis la lecture démarre ; la playlist et les cinq
  segments sont déjà téléchargés avant l'échéance. Un `startTime` passé
  (horloge - `2 s` ou - `5 s`) place la position à ~`2 s` ou ~`5 s` ; au-delà
  de `4911 ms`, la position se fige (`5011 ms`) et `PlayState` passe en
  `BUFFERING` après ~`2 s`. Avec un `startTime` proche de l'horloge, la
  position atteint `4911 ms` puis passe en `BUFFERING` ~`0,9` à `1,0 s` plus
  tard sur cette playlist statique.
- **Répétition de `PLAYING`** : avec le **même** `startTime` (à `2,5 s` et
  `5,0 s`), la lecture continue sans réinitialisation jusqu'à `4911 ms` puis
  `BUFFERING`. Avec un **nouveau** `startTime` (deltas de ~`2,5 s`), la
  position n'est pas remise à 0 : elle se fige/oscille entre `2475` et
  `2522 ms` pendant ~`5 s` après la première répétition, puis reprend à
  ~`7,6 s` en suivant le dernier `startTime` (`2611 ms` contre `2618 ms`
  attendus), sans `BUFFERING` ni nouvelle requête de segment.
- **Pause et reprise** : un `PAUSED` reçu pendant `PLAYING` ignore
  `currentPosition = 2000` ; la position continue brièvement (~`0,25 s`) puis
  se fige à la position courante (~`2716 ms`). À la reprise, avec un
  **nouveau** `startTime` (horloge - `2 s`), un transitoire d'environ `0,4 s`
  maintient la position autour de ~`2,5 s`, puis elle s'aligne sur
  `horloge - nouveau startTime`. Avec le **même** `startTime`, la position
  reprend directement à `horloge - startTime` d'origine (~`4,1 s` à la
  reprise), sans tenir compte de la durée de pause ni de `currentPosition`.

### Points ouverts

- Le déclencheur de la synchronisation temporelle est identifié pour `TIME`
  comme pour `T2ME` : c'est la réception de `SetZoneLead` elle-même, même
  lecteur arrêté et sans `SlaveState`. Le choix entre les deux formes reste
  inexpliqué : un même lecteur arrêté peut choisir l'une ou l'autre d'un
  `SetZoneLead` à l'autre, conserve la forme choisie pendant toute la poignée
  de main et ne bascule pas vers l'autre en cas de non-réponse (test 5).
- La valeur retournée par `SetZoneLead` est `-1` en cas d'échec et un petit
  entier croissant en cas de succès, qui est le timestamp local de zone du
  lecteur (compteur incrémenté à chaque changement de zone, remis à zéro au
  redémarrage). Elle est recopiée dans `a{si}` côté meneur. Le cas d'un
  esclave en échec parmi plusieurs est établi : toute la zone échoue. Restent
  à expliquer le changement d'identifiant de zone observé côté meneur en cas
  d'échec, et le devenir d'un esclave disparu qui ne revient jamais.
- Le meneur contacte les esclaves environ 5 s après `CreateZone` ; un esclave
  injoignable ajoute environ 5 s avant l'abandon, et le retour d'un esclave
  avec le même suffixe d'instance est pris en compte après ~9 s. Le mécanisme
  exact de ces délais et le critère de réassociation (suffixe d'instance, nom
  complet, `DeviceId`) restent à établir. Un relevé antérieur mentionnait la
  valeur `0` pour un esclave injoignable ; nos essais avec un esclave absent
  parmi deux renvoient `-1` pour tous. À rejouer avec un seul esclave
  injoignable.
- L'usage de `A`, de `B`, du champ ASCII et de `TIME` est partiellement
  établi : `TIME = A / 1000` en ms, `A` est l'horloge locale en µs et `B` une
  horloge commune en µs partagée par les deux lecteurs. La finalité de `B` et
  du champ ASCII (ressemblant à une adresse MAC) n'est pas établie, et ces
  valeurs ne sont pas contrôlées lors de l'échange UDP tant que le jeton et le
  format de réponse sont corrects.
- La position de lecture suit `horloge du meneur - startTime` lorsque
  `startTime` est non nul, pour le meneur comme pour l'esclave (test 5 en
  lecture réelle) ; l'esclave convertit l'échéance via le décalage constant
  entre les deux horloges locales. `startTime` est toujours une échéance
  absolue : `startTime = 0` produit d'abord une position transitoire
  `horloge - 0` puis un démarrage près de 0, et enchaîne les segments sans
  `BUFFERING` (test 6). La cause de cet enchaînement sans `BUFFERING`, à
  l'inverse des `startTime` non nuls sur la même playlist statique, reste
  inexpliquée.
- `currentPosition` est ignoré comme position initiale en `PLAYING` et lors
  d'un `PAUSED` reçu pendant une lecture en cours, qui fige la position
  courante ; un `PAUSED` envoyé comme premier état reflétait en revanche
  `currentPosition` (relevé du 20/12). La raison de cette différence n'est pas
  établie.
- Un `SlaveState STOPPED` dont le timestamp est égal ou inférieur au dernier
  timestamp `PLAYING` n'est pas appliqué. La règle exacte de comparaison
  (timestamp seul, état courant, etc.) reste à préciser.
- Les conditions pour rester `PLAYING` et le comportement exact en cas de
  changement de meneur pendant une lecture active restent à préciser. Avec une
  playlist statique et un `startTime` non nul, le lecteur passe en `BUFFERING`
  à la fin du premier segment même si les segments suivants sont déjà
  téléchargés ; `startTime = 0` fait exception (test 6). Le test 7 a montré
  qu'une playlist renouvelée (ajouts ou fenêtre glissante) de segments FLAC
  contigus aux durées variées maintient `PLAYING` sans `BUFFERING` ; restent à
  préciser la contrainte exacte de continuité des numéros de trame FLAC et le
  rôle propre de `EXT-X-TIMESTAMP` et `EXTINF`.
- Le champ `nextStream` n'a déclenché aucune requête HTTP dans nos essais,
  même lorsque l'URL principale échoue ou que la playlist est vide ; sa
  sémantique réelle reste inconnue (par exemple après une lecture réelle
  terminée ou lors d'un changement d'élément).
- Le cas `#EXT-X-PLAYLIST-TYPE:VOD` (segments 2 à 4 seulement) et le
  mécanisme du gel de position (~`2,5 s` pendant ~`5 s`) suivi d'une reprise
  alignée sur le dernier `startTime` après un `PLAYING` répété avec un nouveau
  `startTime` (test 6) ne sont pas expliqués. Le transitoire d'environ `0,4 s`
  après reprise avec un nouveau `startTime`, ainsi que le bref `PAUSED`
  transitoire observé avant `PLAYING` dans deux cas, restent également à
  clarifier.
- Les noms uniques des services média d'un même lecteur peuvent changer en
  cours de session ; les commandes doivent toujours réinterroger le
  propriétaire courant du nom. Une rotation rapide peut aussi être le signe
  d'un redémarrage en boucle du processus média. Pendant le test 5, deux
  cycles où `TIME` restait sans réponse ont coïncidé avec un changement de nom
  unique du service média de l'esclave et une fermeture de session ; le lien
  de cause reste à confirmer.
- **Changement de meneur à l'arrêt (test 8, 26/12)** : un meneur factice peut
  détacher un esclave réel de sa zone réelle par `CreateZone` locale puis
  `SetZoneLead` ; l'esclave adopte l'identifiant de la nouvelle zone et le
  `DeviceId` du meneur factice, avec son timestamp local incrémenté de `1`.
  L'ancien meneur réel conserve son identifiant de zone, voit sa liste
  d'esclaves se vider et son timestamp augmenter de `1`, sans changement du nom
  unique du service média. Entre deux lecteurs réels arrêtés, `CreateZone`
  appelé sur l'ancien esclave avec l'ancien meneur comme esclave inverse les
  rôles et crée une nouvelle zone commune aux deux en ~`0,6 s`. Après arrêt du
  meneur factice, l'esclave réel reste rattaché à sa zone et à son `DeviceId`
  pendant au moins `15 s`, sans reprise automatique ni rotation de nom
  observée. La phase en `PLAYING` reste bloquée tant que le redémarrage en
  boucle du service média observé le 20/12 n'est pas expliqué ; aucun
  changement de nom unique, aucune lecture et aucune variation de volume n'ont
  été observés dans ces phases à l'arrêt. Détail dans [`docs/tests.md`](tests.md),
  test 8.
- Le volume n'est pas établi comme contrat de zone : aucun échange de volume
  n'a été observé sans lecture, et les signaux de volume émis par un meneur
  factice sont ignorés par l'esclave réel. Le test 5 a confirmé qu'une lecture
  réelle peut être menée à volume `0` sur les deux lecteurs, sans analyser les
  signaux de volume pendant cette lecture. Restent à tester le comportement
  pendant une lecture réelle ou une synchronisation active, le rôle respectif
  de `org.alljoyn.Control.Volume` et de `net.allplay.MasterVolume`, ainsi que
  le cas d'un meneur qui annoncerait lui-même `MasterVolume`.

## Être meneur : ce qui est établi et ce qui manque

Cette section sépare trois niveaux : ce qu'un meneur réel fait et que nous
savons reproduire, ce dont la sémantique reste incomplète, et ce qui n'a jamais
été testé. Elle sert de feuille de route pour rendre un lecteur capable de
piloter un autre lecteur.

### Briques du rôle de meneur

| Brique | Établi | Manque |
| --- | --- | --- |
| Découverte et nommage | nom de base `net.allplay.MediaPlayer.i<deviceId>`, instance courante, port `2` pour la zone (nécessaire et suffisant pour `SetZoneLead` et `GetPlayerInfo`) ; lien `ALL_NAMES` nécessaire pour joindre un pair | comportement en cas de rotation d'instance, de nom unique périmé ou de plusieurs lecteurs du même type ; rôle du port `3` |
| `CreateZone` | prend une liste de noms de base, renvoie `(zoneId, timestamp, a{si})` ; le timestamp est un petit compteur local incrémenté à chaque changement de zone ; `a{si}` recopie la valeur renvoyée par le `SetZoneLead` de chaque esclave ; un seul échec (`-1` ou injoignable) annule toute la zone (`-1` pour tous, `OnZoneChanged` vide, sessions fermées) | mécanisme des délais (~5 s avant contact, ~10 s au total pour un injoignable) ; origine du changement d'identifiant de zone en cas d'échec ; différence possible avec un relevé antérieur (`0` pour un esclave injoignable isolé) |
| `SetZoneLead` | envoyé sur la session du port `2` avec l'IP du meneur et le port `11123` ; déclenche la synchronisation UDP même à l'arrêt ; renvoie `-1` en échec (le meneur ferme alors la session de zone) ou le timestamp local de zone de l'esclave, recopié dans `a{si}` | rôle réel de l'IP et du port `11123` (serveur de temps ? autre service ?) ; origine du changement d'identifiant de zone côté meneur en cas de `-1` |
| Canaux de signalisation | session dédiée par esclave sur le port `2`, plus la session du lien `ALL_NAMES` utilisée pour diffuser `OnZoneChanged` et `SlaveState` | quand utiliser l'un ou l'autre canal ; fermeture et reprise des sessions ; comportement si un membre quitte la zone |
| Signaux de zone | `OnZoneChanged(zone, timestamp, a{si})`, `SlaveState(timestamp, état, url, startTime, position, nextStream)`, `PlayerReady`, `SlaveOutOfData` ; signaux de volume `org.alljoyn.Control.Volume.*` et `net.allplay.MasterVolume.*` émis par un meneur factice et acceptés au niveau session | sémantique de `nextStream` ; cadence exacte et règle de comparaison des timestamps ; rôle du volume dans la zone (aucun effet observé sans lecture) |
| Horloge | `TIME` = horloge locale en ms (= `A / 1000`) ; `T2ME` = `A` local µs + champ ASCII + `B` µs commun aux deux lecteurs ; choix `TIME`/`T2ME` à chaque `SetZoneLead`, sans bascule vers l'autre en cas de non-réponse ; `startTime` en ms dans l'horloge locale du meneur, position des deux lecteurs ≈ horloge du meneur - `startTime` | règle du choix `TIME`/`T2ME` ; rôle de `B` et du champ ASCII ; cause des rotations du nom du service média quand la forme choisie reste sans réponse |
| Playlist | format HLS, `EXT-X-TIMESTAMP`, `EXT-X-MEDIA-SEQUENCE`, `EXTINF`, `TARGETDURATION`, fenêtre glissante, `ENDLIST` provoque `STOPPED` ; avec `startTime` non nul, `BUFFERING` en fin de premier segment sur playlist statique, `startTime = 0` enchaîne les segments sans `BUFFERING` ; segments FLAC contigus (numéros de trame d'origine depuis `0`, `STREAMINFO` recalculé) aux durées variées (`1,985` à `4,911 s`), renouvellement par ajout et fenêtre glissante (`MEDIA-SEQUENCE` croissante), polling à `TARGETDURATION / 2`, aucun `BUFFERING` en `PLAYING` ; `PLAY_SYNCHRONIZING` puis `PLAYING` ~`2,5 s` plus tard déclenche un `BUFFERING` initial puis lit sans `BUFFERING` (test 7) | règle exacte d'alignement (`EXT-X-TIMESTAMP`, `EXTINF` distingués de la durée réelle des trames) ; contrainte du décodeur sur la continuité des numéros de trame FLAC ; position près de `0` au `PLAYING` après synchronisation malgré un `startTime` passé ; cause du `BUFFERING` en fin de premier segment statique et de l'exception `startTime = 0`, cas `VOD` |
| Position | `startTime` est une échéance absolue dans l'horloge du meneur (0 = époque 0) ; position ≈ `horloge du meneur - startTime` pour `startTime` non nul (futur : position maintenue à 0 jusqu'à l'échéance ; passé : position correspondante) ; `PAUSED` en cours de lecture fige la position courante et ignore `currentPosition` ; reprise alignée sur `startTime` ; `PLAYING` répété avec le même `startTime` est idempotent, avec un nouveau `startTime` la position se fige ~`2,5 s` pendant ~`5 s` puis reprend sur le dernier `startTime` (tests 5 et 6) | cause du gel après nouveau `startTime`, du transitoire de reprise (~`0,4 s`), différence entre `PAUSED` initial et `PAUSED` en cours de lecture, enchaînement sans `BUFFERING` avec `startTime = 0` |
| Cycle de vie | `release` puis `CreateZone([])` sur le meneur ; retour à `STOPPED` sans changement de volume ; un esclave disparu reste dans la zone au moins 30 s, et un retour avec le même suffixe d'instance rouvre la session du port `2` et reprend les `SlaveState` sans `SetZoneLead` ; à l'arrêt, un meneur factice peut détacher un esclave réel (nouvelle zone, `DeviceId` du meneur factice) et l'ancien meneur garde sa zone avec une liste vide ; un `CreateZone` entre deux lecteurs réels inversés crée une nouvelle zone commune ; un esclave reste rattaché au meneur factice arrêté au moins 15 s (test 8) | changement de meneur pendant une lecture `PLAYING` ; comportement à long terme d'un esclave orphelin ; mécanisme de mise à jour de l'ancien meneur ; éviction d'un esclave disparu qui ne revient pas ; critère de réassociation ; reconnexion après redémarrage |

### Ce qu'il manque à l'outillage local

Le dépôt ne contient pas encore toutes les briques nécessaires pour qu'un
`demo-server` joue un meneur complet. Il sait déjà émettre `SlaveState` et les
signaux de volume (`signal slave-state`, `signal volume-*`, `signal
master-*`), mais les campagnes du 20/12 s'appuient encore sur des scripts hors
dépôt (`/tmp/playlist_http.py`, `/tmp/responder_campaign.py`,
`/tmp/campaign.py`) pour :

- un serveur HTTP de playlist et de segments, avec génération et
  renouvellement ;
- un répondeur UDP `TIME`/`T2ME` avec horloge contrôlée ;
- une boucle périodique de `SlaveState` avec horloge propre et timestamps
  croissants ;
- la gestion complète des sessions d'esclaves (ouverture, fermeture, erreurs).

Tant que ces briques ne sont pas intégrées, un meneur factice n'est pas
reproductible sans scripts externes.

### Plan de test des manques

Les tests sont classés du moins risqué au plus risqué. Les essais avec un vrai
lecteur se font volume à `0` et après relevé frais des noms de service.

1. **`a{si}` et valeur de `SetZoneLead`** (sans lecture) : faire varier la
   valeur renvoyée par le `SetZoneLead` du `demo-server` (constante connue,
   négative, grande, `-1`) et relever le `a{si}` de `OnZoneChanged`. But :
   vérifier si `a{si}` recopie la valeur de retour, un identifiant de session
   ou un horodatage. Ce test ne touche pas à l'état audio. **Fait le 21/12** :
   `a{si}` recopie exactement la valeur renvoyée par `SetZoneLead` ; `-1`
   exclut l'esclave de `OnZoneChanged` et ferme la session de zone. Détail
   dans [`docs/tests.md`](tests.md).
2. **Sessions et erreurs** (sans lecture) : tuer le `demo-server` en cours de
   zone, le relancer avec une autre instance, puis avec la même. Relever les
   tentatives du meneur, la fermeture des sessions, les `OnZoneChanged` et le
   délai de reprise. But : documenter la gestion des membres absents.
   **Fait le 21/12** : un esclave disparu n'est pas évincé immédiatement ; un
   retour avec le même suffixe d'instance rouvre la session du port `2` sans
   `SetZoneLead` ; un `-1` ou un esclave injoignable parmi plusieurs annule
   toute la zone. Détail dans [`docs/tests.md`](tests.md), test 2.
3. **Signaux de volume** (sans lecture) : avec un meneur réel et un esclave
   factice, relever les `Properties.GetAll` et les signaux de volume pendant
   `CreateZone` et `release`, puis reproduire ces signaux depuis un meneur
   factice vers un vrai esclave. But : savoir si le volume fait partie du
   contrat de zone. **Fait le 21/12 sans lecture** : aucun `Properties.GetAll`
   ni signal de volume de zone n'a été observé ; les signaux émis par le meneur
   factice sont reçus par l'esclave réel mais sans effet sur son volume ou son
   état. Un essai pendant une lecture réelle reste à faire. Détail dans
   [`docs/tests.md`](tests.md), test 3.
4. **`nextStream` et port `3`** (sans lecture) : envoyer un `nextStream` non
   vide pointant vers une URL distincte et observer les requêtes HTTP ; faire
   accepter au `demo-server` le port `3` seulement. But : établir l'usage de
   `nextStream` et du port `3`. **Fait le 22/12 sans lecture** : `nextStream`
   n'a déclenché aucune requête HTTP dans les états testés ; limité au port
   `3`, le `demo-server` échoue en `CreateZone = -1`, alors que le port `2`
   seul suffit. Détail dans [`docs/tests.md`](tests.md), test 4.
5. **Horloge et `TIME`/`T2ME`** (lecture réelle, volume `0`) : relever de façon
   passive `A`, `B`, `TIME`, `startTime` et la position sur les deux lecteurs,
   puis tester les correspondances d'échelle et de décalage. Faire répondre le
   répondeur à une seule des deux formes, puis alterner, en journalisant la
   forme demandée. But : expliquer le choix entre `TIME` et `T2ME` et relier
   `startTime` à l'horloge. **Fait le 22/12 avec lecture réelle à volume `0`** :
   `TIME = A / 1000` en ms, `A` est l'horloge locale en µs et `B` une horloge
   commune ; `startTime` est dans l'horloge locale du meneur et la position des
   deux lecteurs suit `horloge du meneur - startTime` ; le choix `TIME`/`T2ME`
   change à chaque `SetZoneLead`, l'esclave ne bascule pas vers l'autre forme
   en cas de non-réponse et échoue après ~50 s. Détail dans
   [`docs/tests.md`](tests.md), test 5.
6. **`startTime` et position** (lecture réelle, volume `0`) : envoyer un
   `startTime` nul, égal à l'horloge du meneur, décalé de quelques secondes, et
   répéter `PLAYING` avec une nouvelle valeur. Relever `PlayState` toutes les
   100 ms et la position. But : expliquer le cas `startTime = 0` et la reprise
   après pause. **Fait le 22/12 avec lecture réelle à volume `0`** :
   `startTime = 0` est une échéance absolue (position transitoire
   `horloge - 0` puis près de 0, enchaînement des segments sans `BUFFERING`) ;
   un `startTime` futur maintient `PLAYING` à position 0 jusqu'à l'échéance ;
   un `startTime` passé place la position en conséquence puis passe en
   `BUFFERING` au-delà de `4911 ms` ; répéter `PLAYING` avec le même
   `startTime` est idempotent ; avec un nouveau `startTime`, la position se
   fige ~`2,5 s` pendant ~`5 s` puis reprend sur le dernier `startTime` ;
   `PAUSED` en cours de lecture ignore `currentPosition` et la reprise suit
   `startTime` (nouveau : transitoire d'environ `0,4 s`). Détail dans
   [`docs/tests.md`](tests.md), test 6.
7. **Playlist générée par un meneur factice** (lecture réelle, volume `0`) :
   servir des playlists de durées et d'alignements différents, avec
   renouvellement et fenêtre glissante, et vérifier le passage
   `PLAY_SYNCHRONIZING` → `PLAYING` sans `BUFFERING` parasite. But : établir les
   propriétés minimales d'une playlist de meneur. **Fait le 24/12 avec lecture
   réelle à volume `0`** : des segments FLAC contigus de durées variées
   (`1,985` à `4,911 s`, trames d'origine conservées) sont enchaînés sans
   `BUFFERING` en renouvellement par ajout comme en fenêtre glissante ; le
   lecteur interroge la playlist à `TARGETDURATION / 2` et télécharge chaque
   nouveau segment une fois ; après `PLAY_SYNCHRONIZING` puis `PLAYING`, un
   `BUFFERING` initial précède une lecture continue sans autre `BUFFERING`.
   Détail dans [`docs/tests.md`](tests.md), test 7. Restent inexpliqués la
   contrainte exacte de continuité des trames FLAC, le rôle propre de
   `EXT-X-TIMESTAMP`/`EXTINF` et la position proche de `0` au démarrage après
   synchronisation malgré un `startTime` passé.
8. **Changement de meneur** (en dernier) : d'abord à l'arrêt, puis en `PLAYING`
   seulement après avoir compris le redémarrage en boucle du service média
   observé le 20/12. Surveiller les noms de service et prévenir l'utilisateur
   avant toute manipulation physique. **Fait à l'arrêt le 26/12** : un meneur
   factice peut détacher un esclave réel de sa zone réelle par `CreateZone`
   locale puis `SetZoneLead` ; l'ancien meneur réel garde son identifiant de
   zone, perd son esclave et incrémente son timestamp ; entre deux lecteurs
   réels arrêtés, `CreateZone` sur l'ancien esclave avec l'ancien meneur comme
   esclave inverse les rôles dans une nouvelle zone commune en ~`0,6 s` ;
   aucun changement de nom de service média n'a été observé, états `STOPPED` et
   volumes inchangés. Après arrêt du meneur factice, l'esclave reste rattaché à
   sa zone au moins `15 s`. La phase en `PLAYING` n'est pas lancée : le
   redémarrage en boucle du 20/12 reste inexpliqué. Détail dans
   [`docs/tests.md`](tests.md), test 8.

## Plan de vérification

Chaque essai doit être précédé d'un relevé frais : lecteurs joignables, zone
courante, état de lecture et nom de service média courant. Ne pas réutiliser
un nom unique observé la veille sans le revérifier.

1. **Pré-requis et état de l'environnement** : confirmer physiquement quels
   lecteurs sont allumés, lequel peut servir de meneur et lequel d'esclave, et
   si les zones actuelles peuvent être libérées ou recréées. Vérifier aussi
   que le réseau de test est inchangé. Fait le 20/12 (deux lecteurs, réseau et
   routeur inchangés, création de zones autorisée).
2. **Déclencheur des requêtes UDP** : comparer à meneur factice trois cas :
   lecteur arrêté, lecteur déjà en `PLAYING` dans une zone réelle, puis
   lecteur arrêté recevant un `SlaveState` `PLAYING`. Pour chaque cas, relever
   le délai et la valeur de retour de `SetZoneLead`, la première requête UDP
   et sa cadence. But : isoler la condition nécessaire au démarrage de la
   synchronisation. **Fait le 20/12 pour les trois cas** (le troisième après
   cycle d'alimentation du lecteur ; l'état `PlayState` pendant la lecture
   n'a pas été relevé dans ce dernier essai). Le second cas a provoqué un
   redémarrage en boucle du service média de l'esclave : à refaire avec
   prudence, de préférence après avoir compris la cause et en surveillant les
   noms de service.
3. **Réponse UDP (`T2ME` et `TIME`)** : avec un écouteur UDP qui répond, faire
   varier successivement l'écho du jeton, l'horloge renvoyée pour `TIME`, le
   compteur local `A`, le champ ASCII, le second compteur `B` (valeur
   courante, `0`, décalages) et le séparateur NUL. Mesurer la cadence et
   l'effet éventuel sur l'état de lecture. But : identifier les champs que le
   lecteur valide ou utilise et distinguer les rôles de `TIME` et `T2ME`.
   **Fait le 20/12 pour les deux formats** (jeton et format validés ; `ms`,
   `A`, `B`, contenu ASCII et NUL non contrôlés dans nos essais). **Fait le
   22/12** : le choix entre `TIME` et `T2ME` est fait à chaque `SetZoneLead` et
   l'esclave ne bascule pas vers l'autre forme en cas de non-réponse (test 5) ;
   l'usage effectif de `B` et du champ ASCII reste inconnu.
4. **`SetZoneLead` et `SlaveState`** : utiliser `demo-server` comme esclave
   factice face à un meneur réel pour faire varier la valeur retournée par
   `SetZoneLead`, puis faire varier les champs de `SlaveState` (horodatage,
   `startTime`, position, URL) envoyés à un vrai esclave. Observer l'état de
   lecture et les requêtes HTTP. But : comprendre quelles valeurs sont
   acceptées et quels champs déclenchent la lecture. **Fait le 20/12 pour les
   champs envoyés à un vrai esclave** : `startTime`, `currentPosition`,
   horodatage de `STOPPED`, états inconnus, URL `404` ou injoignable,
   `nextStream`, `PLAY_SYNCHRONIZING` et `PAUSED` ont été testés. **Fait aussi
   le 20/12 dans le sens inverse** : un meneur réel a créé une zone avec un
   `demo-server` comme esclave, envoyé `SetZoneLead`, `OnZoneChanged`,
   `GetPlayerInfo` et des `SlaveState` `STOPPED` toutes les ~5 s ; la zone a
   ensuite été libérée et le meneur est revenu à son état initial. **Fait
   aussi le 21/12** : la valeur de retour de `SetZoneLead` est recopiée dans
   `a{si}` ; `-1` exclut l'esclave et ferme la session de zone (voir
   [`docs/tests.md`](tests.md)). **Fait aussi le 21/12 pour le volume** :
   aucun échange de volume piloté par la zone sans lecture, dans les deux sens
   (voir test 3). **Fait aussi le 22/12 sans lecture** : `nextStream` non vide
   n'a déclenché aucune requête HTTP dans les états testés, et un esclave
   factice limité au port `3` échoue en `CreateZone = -1` tandis que le port
   `2` seul suffit (voir test 4). **Fait aussi le 22/12 avec lecture réelle à
   volume `0`** : `startTime = 0` est une échéance absolue, un `startTime`
   futur maintient la position à 0 en `PLAYING` jusqu'à l'échéance, un
   `startTime` passé place la position puis passe en `BUFFERING` au-delà de
   `4911 ms` ; `PLAYING` répété avec le même `startTime` est idempotent, avec
   un nouveau `startTime` la position se fige ~`2,5 s` pendant ~`5 s` puis
   reprend sur le dernier `startTime` ; `PAUSED` en cours de lecture ignore
   `currentPosition` et la reprise suit `startTime` (voir test 6).
5. **Playlist et lecture** : faire varier `EXT-X-TIMESTAMP`, la séquence,
   la durée `EXTINF`, le nombre de segments et le renouvellement de la
   playlist. Relever `PlayState`, le rythme de polling et les requêtes de
   segments. But : stabiliser le passage `PLAY_SYNCHRONIZING` → `PLAYING` et
   comprendre les retours en `STOPPED`. **Fait le 20/12** pour les valeurs de
   `EXT-X-TIMESTAMP`, `EXT-X-MEDIA-SEQUENCE`, `EXTINF`, `TARGETDURATION`, le
   nombre de segments, `EXT-X-ENDLIST`, `PLAYLIST-TYPE:VOD`, la playlist
   statique et la fenêtre glissante. Avec une playlist statique, le lecteur
   passe `PLAYING` → `BUFFERING` à la fin du premier segment et interroge la
   playlist selon `TARGETDURATION / 2` ; la fenêtre glissante permet des
   retours ponctuels en `PLAYING`, sans supprimer les `BUFFERING` récurrents.
   **Fait aussi le 22/12 avec lecture réelle à volume `0`** : sur la playlist
   statique de cinq segments, un `startTime` non nul déclenche `BUFFERING` en
   fin de premier segment, tandis que `startTime = 0` enchaîne les segments
   sans `BUFFERING` (test 6). **Fait aussi le 24/12 avec lecture réelle à
   volume `0`** : avec des segments FLAC contigus de durées variées, les
   renouvellements par ajout et les fenêtres glissantes (`MEDIA-SEQUENCE`
   croissante) sont suivis sans `BUFFERING`, et le passage
   `PLAY_SYNCHRONIZING` → `PLAYING` ne produit qu'un `BUFFERING` initial
   pendant la synchronisation ; `TIME` et `T2ME` ont tous deux permis la
   lecture (test 7). Restent inexpliqués la contrainte exacte de continuité
   des numéros de trame FLAC et le rôle propre de `EXT-X-TIMESTAMP`/`EXTINF`.
6. **Corrélation des horloges** : collecter de façon passive, sur les deux
   lecteurs réels, les valeurs `A`, `B` de `T2ME`, la valeur de `TIME` et les
   champs `startTime` / position des `SlaveState`. Tester les correspondances
   d'échelle et de décalage sans modifier les réponses. But : confirmer ou
   infirmer le lien entre `startTime`, `A` et `TIME`. **Fait le 22/12 avec
   lecture réelle à volume `0`** : `TIME = A / 1000`, `B` est commun aux deux
   lecteurs, `startTime` est dans l'horloge locale du meneur et la position des
   deux lecteurs suit `horloge du meneur - startTime` (test 5).
7. **Nettoyage** : libérer les zones de test, arrêter les écouteurs et les
   serveurs HTTP, vérifier qu'aucun état résiduel ne subsiste sur les
   lecteurs. En cas de service média qui tourne en boucle, prévenir
   l'utilisateur avant toute manipulation physique. **Fait le 20/12 et le
   21/12 après chaque campagne, et le 22/12 après les tests 5 et 6** : zones
   de test libérées, serveurs et répondeurs arrêtés, lecteurs revenus à
   `STOPPED`, volumes restaurés et services média stables.

## Ce qui reste hypothétique

- Le délai d'environ 10 secondes pour un esclave injoignable se décompose
  en ~5 s avant le premier contact et ~5 s supplémentaires avant l'abandon ;
  le mécanisme exact (tentatives, temporisation) n'a pas été observé.
- Le rôle du port de session `3` n'est pas établi. Le device réel expose les
  mêmes objets sur `1`, `2` et `3` ; seul le port `2` a été vu utilisé pour
  `SetZoneLead` et `GetPlayerInfo`. Un lecteur factice limité au port `3`
  échoue en `CreateZone = -1` sans que le meneur tente ce port ; limité au
  port `2`, il réussit. Le port `3` pourrait servir pendant une lecture active
  ou à un autre usage non observé.
- Le meneur semble mettre en cache le nom de service de l'esclave. Après la
  disparition d'un lecteur, il conserve la zone et son `a{si}` ; si le même
  suffixe d'instance revient, il rouvre la session du port `2` après ~9 s et
  reprend les `SlaveState` sans renvoyer `SetZoneLead`. Un autre suffixe
  d'instance n'est pas pris en compte pendant au moins 30 s. Le critère exact
  (suffixe, nom complet, `DeviceId`) et la durée de rétention restent
  inexpliqués.
- L'usage de la session du lien `ALL_NAMES` comme canal de diffusion des
  signaux de zone est constaté ; la raison (économiser une session, toucher
  tous les membres de la zone) reste une hypothèse.
- Le passage en `BUFFERING` à la fin du premier segment d'une playlist
  statique, alors que les segments suivants ont déjà été téléchargés, n'est
  pas expliqué. Il pourrait venir d'une attente de renouvellement de playlist
  ou d'un état interne du lecteur, mais aucune preuve ne permet encore de
  trancher. L'exception observée avec `startTime = 0` (enchaînement des
  segments sans `BUFFERING`) n'est pas non plus expliquée.
- Après `PLAY_SYNCHRONIZING` puis `PLAYING` reçu ~`2,5 s` plus tard avec le
  même `startTime`, la position observée au démarrage est proche de `0`
  (`157 ms` dans le test 7) au lieu d'environ `2,5 s` : on ne sait pas si
  `startTime` est réinitialisé lors de cette transition ou si le
  préchargement décale la référence de position.
- `startTime = 0` est une échéance absolue (époque 0) et non une absence
  d'échéance : la position passe brièvement par `horloge - 0` puis démarre près
  de 0 (test 6). Restent inexpliqués l'enchaînement sans `BUFFERING` dans ce
  cas, le gel de position (~`2,5 s` pendant ~`5 s`) suivi d'une reprise alignée
  sur le dernier `startTime` après un `PLAYING` répété avec un nouveau
  `startTime`, et le transitoire d'environ `0,4 s` après reprise avec un
  nouveau `startTime`.
- Un `PAUSED` reçu pendant `PLAYING` fige la position courante et ignore
  `currentPosition`, alors qu'un `PAUSED` envoyé comme premier état reflétait
  `currentPosition` dans le relevé du 20/12 ; la cause de cette différence
  n'est pas établie.
- Le choix entre `TIME` et `T2ME` à chaque `SetZoneLead` reste inexpliqué ; le
  rôle de l'horloge commune `B` et du champ ASCII ressemblant à une adresse MAC
  n'est pas établi, et les rotations du nom unique du service média observées
  pendant deux attentes sans réponse à `TIME` restent à expliquer.
- Le comportement observé avec `#EXT-X-PLAYLIST-TYPE:VOD` (segments 2 à 4
  seulement) n'a pas été reproduit ; il peut s'agir d'un état résiduel de la
  campagne ou d'une différence réelle de traitement.
- La sémantique du champ `nextStream` de `SlaveState` n'est pas établie : dans
  nos essais, il n'a déclenché aucune requête HTTP.
- Le volume n'est pas établi comme contrat de zone. Les signaux
  `org.alljoyn.Control.Volume.*` et `net.allplay.MasterVolume.*` émis sur la
  session de zone d'un esclave réel n'ont produit aucun effet observable sans
  lecture, et le meneur réel disponible n'a interrogé ni diffusé le volume de
  son esclave factice. Le comportement en lecture réelle et la répartition des
  rôles entre `Control.Volume` et `MasterVolume` restent inconnus.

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
3. `AcceptSession` sur le port `1`, puis `GetPlayerInfo` (un relevé antérieur
   mentionnait aussi `Properties.GetAll("org.alljoyn.Control.Volume")`, non
   reproduit au test 3) ;
4. `OnZoneChanged`, `SlaveState` et, le cas échéant, signaux de volume ou de
   lecture.

Sans le lien `ALL_NAMES`, le meneur résout le nom de l'esclave sur son propre
bus, échoue, et abandonne la session de zone sans envoyer `SetZoneLead`.

## Références

- [`introspection/port-1/net/allplay/MediaPlayer.xml`](../introspection/port-1/net/allplay/MediaPlayer.xml) :
  signatures de `CreateZone`, `SetZoneLead`, `OnZoneChanged`, `SlaveState`.
- [`docs/tests.md`](tests.md) : avancement et résultats des tests du rôle de
  meneur.
- [`crates/demo-server/`](../crates/demo-server/) : lecteur factice et traces
  utilisés pour ces observations.
- [`crates/demo-server/README.md`](../crates/demo-server/README.md) : options
  `--link`, `--join` et commandes de la console.
