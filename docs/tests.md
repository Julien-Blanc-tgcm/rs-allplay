# Suivi des tests du rôle de meneur

Ce document trace l'avancement et les résultats des tests définis dans
[`docs/zones.md`](zones.md), section « Être meneur : ce qui est établi et ce
qui manque ». Les faits de protocole établis sont reportés dans `zones.md`,
qui reste la référence ; ce document conserve le déroulé, les mesures et les
points encore ouverts de chaque test.

## Conventions

- Les lecteurs réels sont désignés par leur rôle (`meneur réel`, `esclave
  réel`) ; les identifiants de device, noms uniques, adresses et identifiants
  de zone sont remplacés par des valeurs génériques (`<deviceId>`, `Z1`, etc.).
- Chaque campagne commence par une découverte fraîche des lecteurs et de leurs
  noms de service courants.
- Aucun essai avec lecture réelle n'est lancé sans confirmation ; le volume est
  alors réglé à `0` au préalable.
- À la fin de chaque campagne, les zones de test sont libérées, les processus
  arrêtés et l'état des lecteurs vérifié.

## Avancement

| N° | Test | Statut | Date |
| --- | --- | --- | --- |
| 1 | `a{si}` et valeur de retour de `SetZoneLead` | **Fait** | 21/12/2026 |
| 2 | Sessions et erreurs (membre absent, relance) | **Fait** | 21/12/2026 |
| 3 | Signaux de volume | **Fait** | 21/12/2026 |
| 4 | `nextStream` et port `3` | **Fait** | 22/12/2026 |
| 5 | Horloge `TIME`/`T2ME` et corrélation | **Fait** | 22/12/2026 |
| 6 | `startTime` et position | **Fait** | 22/12/2026 |
| 7 | Playlist générée par un meneur factice | **Fait** | 24/12/2026 |
| 8 | Changement de meneur | **En cours** (phase à l'arrêt faite) | 26/12/2026 |

## Test 1 — `a{si}` et valeur de retour de `SetZoneLead`

**Objectif** : déterminer ce que contient la valeur associée à chaque esclave
dans `a{si}` (`CreateZone` et `OnZoneChanged`). Hypothèse testée : c'est la
valeur renvoyée par le `SetZoneLead` de l'esclave.

**Montage** : un meneur réel arrêté, volume inchangé (`12`), et un
`demo-server` comme esclave factice, relié au meneur par un lien `ALL_NAMES`.
La commande `join` du `demo-server` appelle `CreateZone([esclave])` sur le
meneur, qui ouvre la session de zone et envoie `SetZoneLead`.

**Moyen de contrôle** : le `demo-server` expose désormais la commande de
console `zone-lead-return <ENTIER|horloge>`, qui force la valeur renvoyée par
son handler `SetZoneLead` (et retenue comme horodatage local). La valeur est
aussi tracée dans le journal (`retour=...`). `horloge` rétablit le comportement
par défaut (millisecondes Unix tronquées en `i32`).

**Déroulé** : pour chaque valeur, un cycle `join` → observation de
`OnZoneChanged` et de la réponse `CreateZone` → `release`, sur le même
`demo-server` et sans redémarrage du meneur.

### Résultats

| Valeur forcée | Retour de `SetZoneLead` | `a{si}` dans `OnZoneChanged` | `a{si}` dans la réponse `CreateZone` | Timestamp de zone |
| --- | --- | --- | --- | --- |
| `12345` | `12345` | `12345` | `12345` | 14 |
| `-42` | `-42` | `-42` | `-42` | 16 |
| `2000000000` | `2000000000` | `2000000000` | `2000000000` | 18 |
| `-1` | `-1` | absent (`{}`) | `-1` | 20 |
| `0` | `0` | `0` | `0` | 22 |
| horloge | `-1748561686` | `-1748561686` | `-1748561686` | 24 |

Observations complémentaires :

- Pour chaque cas réussi, la valeur de `a{si}` est exactement l'entier `i32`
  renvoyé par le `SetZoneLead` de l'esclave, sans transformation : positif,
  négatif, `0` ou `2000000000` sont recopiés tels quels.
- Avec `-1`, le meneur ferme la session de zone ouverte sur le port `2`
  environ 30 ms après le retour du handler, émet `OnZoneChanged` avec une carte
  vide, mais la réponse `CreateZone` contient encore `{esclave: -1}`. Dans ce
  cas précis, l'identifiant de zone passé à `SetZoneLead` diffère de
  l'identifiant annoncé ensuite dans `OnZoneChanged` et renvoyé par
  `CreateZone`.
- Le timestamp de zone du meneur augmente de `1` à chaque `CreateZone`, qu'il
  s'agisse d'un `join` ou d'un `release` (14, 15, 16, …, 25). Le timestamp de
  zone est donc indépendant de `a{si}`.
- Les `OnZoneChanged` d'un même changement sont émis sur la session de zone du
  port `2` et sur la session du lien `ALL_NAMES`.
- L'ancienne valeur observée le 20/12 (`-1786863202`) correspondait à
  l'horloge du `demo-server` (millisecondes Unix tronquées en `i32`) au moment
  de son `SetZoneLead`.

### Conclusion

**Hypothèse confirmée** : `a{si}` associe à chaque esclave la valeur `i32`
renvoyée par son `SetZoneLead`. Pour un vrai lecteur, c'est son horodatage
local de zone (petit compteur croissant observé côté meneur réel). La valeur
`-1` est traitée comme un échec : l'esclave est exclu de `OnZoneChanged` et la
session de zone est fermée. La réponse `CreateZone` continue néanmoins de
renvoyer la valeur `-1` pour cet esclave.

### Points encore ouverts

- Pourquoi l'identifiant de zone passé à `SetZoneLead` diffère de celui
  annoncé ensuite quand l'esclave répond `-1` (nouvelle zone créée après
  échec, identifiant provisoire, etc.).
- Comportement avec plusieurs esclaves dont un seul répond `-1` : la zone
  est-elle créée avec les autres, ou refusée ? **Résolu par le test 2** : un
  seul `-1` fait échouer toute la zone (`-1` pour tous, `OnZoneChanged` vide,
  sessions de zone fermées).
- Ce que le meneur fait de `a{si}` au-delà de l'afficher : s'en sert-il pour
  comparer ou reprendre une zone après reconnexion ? **Test 2** : après
  disparition puis retour d'un esclave avec le même suffixe d'instance, le
  meneur conserve la zone et son `a{si}` inchangés et ne renvoie pas
  `SetZoneLead` ; l'usage interne de `a{si}` reste inconnu.

### Nettoyage

Zones libérées après chaque cas et en fin de campagne. Le meneur réel est
revenu à sa zone vide (timestamp `25`), `STOPPED`, volume inchangé (`12`), et
le `demo-server` a été arrêté. Aucune lecture audio n'a été déclenchée.

### Reproduire

```sh
cargo run -p demo-server -- \
  --device-id 00000000-0000-0000-0000-000000000001 --instance testasi01 \
  --name "Demo test asi" --link <nom de service du meneur>

# dans la console du demo-server :
zone-lead-return 12345
join <nom de service du meneur>
release
```

## Test 2 — Sessions et erreurs (membre absent, relance)

**Objectif** : documenter la gestion des membres absents et des erreurs de
création de zone : réaction du meneur à la disparition brutale d'un esclave,
reprise après relance avec un autre suffixe d'instance puis avec le même,
effet d'un esclave répondant `-1` parmi plusieurs, et d'un esclave
injoignable.

**Montage** : un meneur réel arrêté, volume inchangé (`12`), et un ou deux
`demo-server` reliés au meneur par un lien `ALL_NAMES`. Chaque `demo-server`
utilise un `deviceId` de documentation distinct. Les esclaves annoncés dans
`CreateZone` sont leurs noms de base
`net.allplay.MediaPlayer.i<deviceId>`. La commande `join` accepte désormais
une liste d'esclaves séparés par des virgules.

**Observation du meneur** : `GetPlayerInfo` (`player_cmd info`) est relevé
toutes les 1 à 1,5 s pour suivre la zone, son timestamp et le dictionnaire
`a{si}`. Les journaux des `demo-server` donnent les sessions reçues, les
`SetZoneLead`, les `OnZoneChanged` et les pertes de session.

### Phase A — Disparition brutale et relance

1. Un `demo-server` (deviceId `…0010`, instance `testerr01`) rejoint la zone
   du meneur. `CreateZone` renvoie une zone `Z`, le timestamp `34` et
   `a{si} = {esclave: -1747153638}` (valeur d'horloge du `SetZoneLead`).
2. Le `demo-server` est tué avec `kill -9` en cours de zone. Pendant les 30 s
   qui suivent, `GetPlayerInfo` renvoie toujours la même zone `Z`, le même
   timestamp `34` et le même `a{si}` : le meneur ne retire pas l'esclave
   disparu, ne ferme pas la zone et n'émet pas d'`OnZoneChanged`.
3. Le `demo-server` est relancé avec le même deviceId mais une autre instance
   (`testerr02`), sans appeler `join`. Pendant 30 s, le meneur n'ouvre aucune
   session vers lui, n'envoie ni `SetZoneLead` ni `OnZoneChanged` ; l'état de
   la zone reste inchangé. (Un seul relevé `info` a expiré pendant cette
   fenêtre, sans changement d'état aux relevés suivants.)
4. Le `demo-server` est relancé avec le même deviceId et le même suffixe
   d'instance (`testerr01`), sans appeler `join`. Environ **9,2 s** après son
   démarrage, le meneur ouvre une session sur son port `2` et reprend
   l'émission de `SlaveState` toutes les ~5 s. Il n'envoie ni `SetZoneLead`,
   ni `GetPlayerInfo`, ni `OnZoneChanged` ; la zone `Z` et son `a{si}`
   restent inchangés. Le meneur réassocie donc l'esclave à sa zone existante
   sans renégocier le timestamp.
5. Un `join` explicite depuis ce `demo-server` crée ensuite une nouvelle zone
   (timestamp `35`, nouvel `a{si}`), qui remplace l'ancienne ; `release`
   incrémente le timestamp à `36`.

### Phase B — Un esclave répond `-1` parmi deux

Deux `demo-server` A (deviceId `…0021`, instance `testmulti01`) et B
(deviceId `…0022`, instance `testmulti02`) sont reliés au meneur. A est forcé
à renvoyer `-1` (`zone-lead-return -1`) ; B garde la valeur d'horloge par
défaut. `join` annonce la liste `[A, B]`.

- Le meneur ouvre une session de zone vers A et vers B environ 5,1 s après
  `CreateZone`. B renvoie d'abord sa valeur d'horloge (`-1747018357`), puis A
  renvoie `-1`.
- Environ 20 à 60 ms après le `-1` de A, le meneur ferme les sessions de zone
  des **deux** esclaves, émet `OnZoneChanged(zone, 37, {})` sur les sessions
  ouvertes des deux `demo-server` et renvoie `CreateZone = {A: -1, B: -1}`.
  B, qui avait pourtant répondu favorablement, est donc traité comme en échec.
- L'identifiant de zone passé à `SetZoneLead` diffère de l'identifiant final
  renvoyé par `CreateZone` et présent dans `OnZoneChanged`.
- Le timestamp de zone passe quand même à `37` ; le `release` suivant le porte
  à `38`.

### Phase C — Un esclave injoignable parmi deux

Un `demo-server` A (deviceId `…0031`, instance `testunreach01`) est relié au
meneur ; `join` annonce `[A, absent]` où `absent` est un deviceId sans lecteur
(`…0099`).

- Le meneur ouvre une session de zone vers A environ 5,1 s après `CreateZone`
  et `SetZoneLead` sur A renvoie la valeur d'horloge (`-1747001957`).
- Environ 4,9 s plus tard, le meneur ferme la session de A, émet
  `OnZoneChanged(zone, 39, {})` et renvoie `CreateZone = {A: -1, absent: -1}`
  au bout d'environ **10,1 s** (10,3 s mesurés depuis l'envoi de la commande
  `join`). L'identifiant de zone passé à `SetZoneLead` diffère là encore de
  l'identifiant final.
- Aucune zone partielle n'est conservée : `release` ramène ensuite le meneur
  à une zone vide au timestamp `40`.

### Conclusion

- **Un seul échec suffit à annuler toute la création de zone** : réponse `-1`
  d'un esclave ou esclave injoignable. Le meneur ferme alors les sessions de
  zone de tous les membres, émet un `OnZoneChanged` vide et renvoie `-1` pour
  chaque esclave, y compris ceux qui avaient répondu favorablement. Le
  timestamp de zone est tout de même incrémenté.
- Dans tous les cas d'échec observés, l'identifiant de zone envoyé à
  `SetZoneLead` diffère de l'identifiant final annoncé par `OnZoneChanged` et
  renvoyé par `CreateZone`. Pour un succès, les deux identifiants coïncident.
- La disparition brutale d'un esclave n'entraîne aucune éviction immédiate :
  le meneur conserve la zone et le `a{si}` d'origine au moins 30 s. Si
  l'esclave revient avec le **même suffixe d'instance**, le meneur rouvre une
  session sur le port `2` après ~9 s et reprend les `SlaveState`, sans
  renvoyer `SetZoneLead` ni modifier `a{si}`. Avec un autre suffixe
  d'instance, aucune tentative n'a été observée pendant 30 s.
- Le meneur contacte les esclaves environ 5 s après `CreateZone` ; un esclave
  injoignable ajoute environ 5 s avant l'abandon.

### Points encore ouverts

- Mécanisme exact des temporisations : ~5 s avant le premier contact de
  `CreateZone`, ~5 s supplémentaires en cas d'esclave injoignable, et ~9 s
  avant la reconnexion à un esclave revenu avec le même suffixe d'instance.
- Devenir d'un esclave disparu qui ne revient jamais : le meneur finit-il par
  l'évincer, ou la zone reste-t-elle bloquée indéfiniment avec son entrée ?
- Critère exact de réassociation : suffixe d'instance, nom de service complet
  ou `DeviceId` mis en cache. Le comportement avec un vrai lecteur qui change
  de nom unique ou de suffixe d'instance reste à vérifier.
- L'usage interne de `a{si}` après reconnexion : la valeur d'origine est
  conservée, mais rien n'indique si le meneur la compare ou la réutilise.
- Un relevé antérieur mentionnait la valeur `0` pour un esclave injoignable ;
  nos essais avec un esclave absent parmi deux renvoient `-1` pour tous et
  annulent la zone. À rejouer avec un seul esclave injoignable.
- L'origine du changement d'identifiant de zone en cas d'échec reste
  inexpliquée (identifiant provisoire abandonné, nouvelle zone créée après
  échec, etc.).

### Nettoyage

Après les trois phases, toutes les zones de test sont libérées : le meneur
réel est revenu à une zone vide (timestamp `40`), les deux lecteurs réels sont
`STOPPED`, leurs volumes sont inchangés et aucun `demo-server` ne reste
actif. Aucune lecture audio n'a été déclenchée.

### Reproduire

```sh
# Phase A : esclave dans une zone, puis kill -9 et relance
cargo run -p demo-server -- \
  --device-id 00000000-0000-0000-0000-000000000010 --instance testerr01 \
  --name "Demo test err" --link <nom de service du meneur>
# dans la console : join <nom de service du meneur>
# puis tuer le processus et relancer avec --instance testerr02, puis testerr01

# Phase B : un esclave sur deux répond -1
cargo run -p demo-server -- \
  --device-id 00000000-0000-0000-0000-000000000021 --instance testmulti01 \
  --name "Demo test multi A" --link <nom de service du meneur>
cargo run -p demo-server -- \
  --device-id 00000000-0000-0000-0000-000000000022 --instance testmulti02 \
  --name "Demo test multi B" --link <nom de service du meneur>
# dans la console de A : zone-lead-return -1
# puis dans A :
#   join <nom de service du meneur> \
#     net.allplay.MediaPlayer.i00000000-0000-0000-0000-000000000021,\
#     net.allplay.MediaPlayer.i00000000-0000-0000-0000-000000000022
```

## Test 3 — Signaux de volume

**Objectif** : déterminer si les échanges de volume (`Properties.GetAll` /
`Properties.Get`, signaux `org.alljoyn.Control.Volume.*` et
`net.allplay.MasterVolume.*`) font partie du contrat de zone, dans les deux
sens : meneur réel face à un esclave factice, puis meneur factice face à un
esclave réel. Aucun essai n'a déclenché de lecture audio.

**Outillage ajouté au `demo-server`** :

- filtres d'abonnement pour les signaux `org.alljoyn.Control.Volume.*`,
  `net.allplay.MasterVolume.*` et `PropertiesChanged` ;
- commandes de console `signal volume-changed <N>`,
  `signal volume-mute <bool>`, `signal volume-enabled <bool>`,
  `signal master-volume-changed <N>`, `signal master-local-ratio
  <CLÉ=RATIO,...>`, `signal master-mute <bool>` et
  `signal master-enabled <bool>`. Elles émettent le signal correspondant sur
  la session de zone de chaque esclave local (session ouverte par le
  `demo-server` quand il est meneur factice).

Le `demo-server` expose `org.alljoyn.Control.Volume` (portée par
`MediaPlayerObject`) et conserve un volume local, mais n'implémente pas
`net.allplay.MasterVolume`. Son annonce `About` réelle comporte quatre
interfaces média (`net.allplay.MediaPlayer`, `net.allplay.ZoneManager`,
`net.allplay.MCU`, `org.alljoyn.Control.Volume`).

### Phase A — Meneur réel et esclave factice

Un meneur réel arrêté (volume `12`, `STOPPED`) et un `demo-server` relié à lui
par un lien `ALL_NAMES` (`--link`). La commande `join` appelle
`CreateZone([nom de base de l'esclave factice])`.

- Pendant `CreateZone`, le meneur ouvre la session du port `2`, envoie
  `SetZoneLead`, émet `OnZoneChanged` et `SlaveState`, mais n'appelle ni
  `Properties.GetAll` ni `Properties.Get` sur le volume, et n'émet aucun signal
  `org.alljoyn.Control.Volume.*` ou `net.allplay.MasterVolume.*` vers
  l'esclave factice.
- Pendant `release`, même constat : aucun échange de volume. Le meneur revient
  à une zone vide, volume `12` ; le second lecteur réel reste à `STOPPED`,
  volume `10`.

### Phase A2 — Variations du volume du meneur réel

Même montage, puis le volume propre du meneur est modifié par ses commandes
(`set-volume`, `mute`, `unmute`), avant restauration à `12`.

- Les changements de volume du meneur réel émettent bien
  `org.alljoyn.Control.Volume.VolumeChanged` et `MuteChanged` sur la session
  que le `demo-server` a ouverte vers lui (celle où il s'est abonné). Aucun
  signal `net.allplay.MasterVolume.*` n'est émis sur cette session.
- Aucun `Properties.GetAll` / `Properties.Get` de volume n'est envoyé du
  meneur vers l'esclave factice, et aucun signal de volume n'est émis vers la
  session de zone de l'esclave.
- Les volumes restent inchangés de part et d'autre (`12` et `10`) et la zone
  est libérée à la fin.

### Phase A3 — Esclave factice annonçant `MasterVolume`

Pour vérifier que l'absence de `net.allplay.MasterVolume` dans l'annonce de
l'esclave factice n'expliquait pas l'absence d'échanges, un patch temporaire
du `demo-server` a ajouté `net.allplay.MasterVolume` à la liste d'interfaces
de son annonce `About` (sans implémenter l'interface). Un cycle `join` /
`release` a été rejoué avec le meneur réel.

- Le meneur envoie toujours `SetZoneLead`, `OnZoneChanged` et les
  `SlaveState`, mais n'appelle toujours ni `Properties.GetAll` ni
  `Properties.Get` sur le volume et n'émet aucun signal de volume.
- Le patch a été retiré après l'essai : le `demo-server` conserve son annonce
  réelle à quatre interfaces.

### Phase B1 — Meneur factice et esclave réel

Un `demo-server` meneur factice (sans lecture) lance
`create net.allplay.MediaPlayer.i<deviceId de l'esclave>.<instance>`. Le vrai
esclave, arrêté, a un volume `10`, `mute:false`, `enabled:true`, position
`4911` ms.

- Le meneur factice crée une zone, ouvre une session vers l'esclave et envoie
  `SetZoneLead` (retour `101`). Le meneur factice émet `OnZoneChanged` avec
  `{esclave: 101}`.
- Signaux émis vers l'esclave sur la session de zone, et reçus par le client
  (`demo-server` les trace comme émis ; l'esclave réel ne renvoie aucune
  erreur de session) :
  `org.alljoyn.Control.Volume.VolumeChanged` (`11` puis `10`),
  `MuteChanged` (`true` puis `false`), `EnabledChanged` (`false` puis `true`) ;
  `net.allplay.MasterVolume.VolumeChanged` (`11` puis `10`),
  `LocalRatioChanged` (`{clé: 0.5}` puis `{clé: 1.0}`), `MuteChanged`
  (`true` puis `false`), `EnabledChanged` (`false` puis `true`).
- Aucun effet observable côté esclave réel : son volume reste `10`
  (`mute:false`, `enabled:true`), son état reste `STOPPED` (position
  `4911` ms), sa zone et son timestamp (`101`) sont inchangés, et aucun appel
  entrant `Properties.Get` / `Properties.GetAll` ni autre réaction n'est
  observé vers le meneur factice.
- Après arrêt du meneur factice, `release` sur l'esclave réel libère la zone
  (zone vide, timestamp `102`, `a{si}` vide) ; volume `10`, `STOPPED`.

**Différence d'annonces observée** : le meneur réel annonce quatre interfaces
média (ci-dessus) tandis que l'esclave réel en annonce sept sur le même objet
(`+ net.allplay.MasterVolume`, `net.allplay.InputSelector`,
`net.allplay.Notification`) et expose `/net/allplay/MediaPlayer/Playlist`
(`net.allplay.Playlist`). Cette différence de modèle ou de firmware peut
expliquer des comportements différents selon le lecteur ; elle est notée sans
généralisation.

### Conclusion

- **Aucun échange de volume piloté par la zone n'a été observé sans lecture** :
  ni le meneur réel n'interroge le volume d'un esclave factice (même quand
  celui-ci annonce `net.allplay.MasterVolume`), ni un esclave réel ne réagit
  aux signaux de volume émis sur sa session de zone.
- Les signaux `org.alljoyn.Control.Volume.*` observés depuis le meneur réel en
  phase A2 correspondent à la diffusion de ses propres changements de volume
  vers une session où le client s'est abonné ; ils ne constituent pas un
  échange de volume de zone.
- Les signaux de volume `org.alljoyn.Control.Volume.*` et
  `net.allplay.MasterVolume.*` sont acceptés au niveau session par l'esclave
  réel mais ignorés au niveau de son état observable (volume, muet, lecture,
  zone) dans le scénario testé. Le volume n'est donc pas établi comme contrat
  de zone.

### Points encore ouverts

- Les signaux et appels de volume pendant une lecture réelle (`PLAYING`) ou
  une synchronisation active n'ont pas été testés : le volume peut dépendre
  du mode de lecture ou d'un autre contrôleur.
- Un meneur qui annoncerait lui-même `net.allplay.MasterVolume` (comme
  l'esclave réel de la phase B1) pourrait avoir un comportement différent ;
  le meneur réel disponible n'expose que quatre interfaces.
- La sémantique et le rôle respectifs de `org.alljoyn.Control.Volume`
  (volume local, `enabled`, `mute`) et de `net.allplay.MasterVolume`
  (`VolumeChanged`, `LocalRatioChanged`, `MuteChanged`, `EnabledChanged`)
  restent à préciser, ainsi que les circonstances où un lecteur réel les
  émet ou les applique.
- Un éventuel mécanisme de volume par zone passant par `Properties.Set` ou
  par une autre interface non observée n'a pas été recherché.

### Nettoyage

Zones libérées après chaque phase et en fin de campagne. Les deux lecteurs
réels sont restés `STOPPED`, à leurs volumes d'origine (`12` pour le meneur,
`10` pour l'esclave), sans lecture audio déclenchée ; aucun `demo-server` ne
reste actif.

### Reproduire

```sh
# Phase A/A2 : meneur réel, esclave factice
cargo run -p demo-server -- \
  --device-id 00000000-0000-0000-0000-000000000042 --instance testvol02 \
  --name "Demo test volume" --link <nom de service du meneur>
# dans la console du demo-server :
join <nom de service du meneur>
# observer les appels/signaux tracés, puis :
release

# Phase B1 : meneur factice, esclave réel
cargo run -p demo-server -- \
  --device-id 00000000-0000-0000-0000-000000000051 --instance testlead01 \
  --name "Demo test lead" \
  --time-server-ip 192.0.2.43 --time-server-port 11123
# dans la console du demo-server :
create net.allplay.MediaPlayer.i<deviceId de l'esclave>.<instance>
signal volume-changed 11
signal volume-changed 10
signal volume-mute true
signal volume-mute false
signal volume-enabled false
signal volume-enabled true
signal master-volume-changed 11
signal master-volume-changed 10
signal master-local-ratio \
  net.allplay.MediaPlayer.i<deviceId de l'esclave>.<instance>=0.5
signal master-mute true
signal master-mute false
signal master-enabled false
signal master-enabled true
release
```

> Noter que la commande `release` du meneur factice libère sa zone locale.
> Pour libérer la zone de l'esclave réel après l'arrêt du `demo-server`, il
> faut appeler une libération (`CreateZone([])`) sur le service média de
> l'esclave lui-même.

## Test 4 — `nextStream` et port `3`

**Objectif** : établir si le champ `nextStream` de `SlaveState` déclenche des
requêtes HTTP et quel est le rôle du port de session `3`. Aucune lecture audio
n'est déclenchée.

**Montage** :

- **Phase A (`nextStream`)** : un `demo-server` meneur factice (deviceId
  générique `…0064`, instance `testnext04`) crée une zone avec l'esclave réel
  (`STOPPED`, volume `10`) et lui envoie `SetZoneLead` avec l'adresse
  de test `192.0.2.43` et le port `11123`. Un serveur HTTP sur `8086` sert les
  URL principales et renvoie `404` à `/next.m3u8` ; un répondeur UDP répond aux
  requêtes `T2ME`/`TIME` (601 requêtes reçues pendant la phase). Chaque
  `SlaveState` porte un `nextStream` non vide vers `/next.m3u8`, distinct de
  l'URL principale. Les URL principales choisies ne peuvent pas produire de
  son : `404`, playlist vide avec `ENDLIST`, ou playlist à un segment dont le
  segment répond `404`.
- **Phase B (`port 3`)** : un `demo-server` esclave factice est relié au meneur
  réel (`STOPPED`, volume `38`) par `--link`, limité au seul
  port média `3` (`--media-ports 3`), puis appelle `join` sur le meneur réel.
  Un contrôle B2 est rejoué avec `--media-ports 2` seulement.

### Résultats — phase A

Le `SetZoneLead` de la phase A aboutit (retour `105`, recopié dans `a{si}`)
et le meneur factice reçoit les `Properties.Get PlayState` et les réponses
attendues. Les relevés HTTP et `PlayState` sont les suivants :

| État envoyé | URL principale | `nextStream` | Requêtes HTTP observées | État final |
| --- | --- | --- | --- | --- |
| `STOPPED` | `/missing.m3u8` | `/next.m3u8` | aucune | `STOPPED` |
| `PAUSED` | `/missing.m3u8` | `/next.m3u8` | 2 `GET /missing.m3u8` → `404` | `STOPPED` |
| `PLAY_SYNCHRONIZING` | `/missing.m3u8` | `/next.m3u8` | 2 `GET /missing.m3u8` → `404` | `STOPPED` |
| `PLAYING` | `/missing.m3u8` | `/next.m3u8` | 2 `GET /missing.m3u8` → `404` | `STOPPED` |
| `PLAYING` | `/playlist.m3u8` (vide, `ENDLIST`) | `/next.m3u8` | 4 `GET /playlist.m3u8` → `200` | `STOPPED` |
| `PLAYING` | `/playlist.m3u8` (1 segment) | `/next.m3u8` | 2 `GET /playlist.m3u8` → `200`, 2 `GET /segment/0.flac` → `404` | `STOPPED` |
| `STOPPED` final | vide | vide | aucune | `STOPPED` |

- **Aucune requête vers `/next.m3u8` n'a été observée**, dans aucun des états
  testés, y compris quand l'URL principale échoue (`404`), quand la playlist
  est vide avec `ENDLIST` ou quand le segment principal échoue (`404`).
- Dès que l'état n'est pas `STOPPED` (`PAUSED`, `PLAY_SYNCHRONIZING`,
  `PLAYING`), le lecteur appelle `Properties.Get PlayState` et émet des
  requêtes vers l'URL principale, même si celle-ci est en `404`. En
  `STOPPED`, aucune requête HTTP n'est émise.
- `PlayState` reste `STOPPED` pendant tous les essais (position résiduelle
  `4911` ms après `SetZoneLead`), le volume reste `10` et aucun son n'est
  produit.

### Résultats — phase B

- **B1, port `3` seul** : le `demo-server` annonce et lie uniquement le port
  `3`. Le `CreateZone` du meneur réel met environ **10,3 s**, renvoie
  `{esclave: -1}` et émet un `OnZoneChanged` avec une carte vide (nouvelle
  zone, timestamp incrémenté). Aucune demande de session n'atteint le port
  `3`, aucun `SetZoneLead` ni `GetPlayerInfo` n'est reçu. Le meneur ne tente
  donc pas le port `3` en repli lorsque le port `2` est absent.
- **B2, port `2` seul (contrôle)** : le même montage avec `--media-ports 2`
  réussit. Le meneur réel ouvre une session sur le port `2` environ `0,2 s`
  après `CreateZone`, envoie `SetZoneLead`, émet `OnZoneChanged` avec le
  timestamp de l'esclave, puis appelle deux fois `GetPlayerInfo` sur la même
  session du port `2`. Le port `1` n'est pas sollicité dans cette séquence.

### Conclusion

- **`nextStream` n'est pas utilisé comme URL de repli ou de téléchargement
  dans les états testés** : seul le champ URL principal déclenche des requêtes
  HTTP. Sa sémantique réelle reste inconnue.
- **Le port `3` n'est pas un repli pour la création de zone** : limité au port
  `3`, le `demo-server` échoue (`CreateZone = -1`) sans recevoir de session ;
  limité au port `2`, il suffit à `SetZoneLead`, `OnZoneChanged` et
  `GetPlayerInfo`. Le rôle du port `3` reste non établi.

### Points encore ouverts

- Les conditions dans lesquelles `nextStream` serait utilisé n'ont pas été
  reproduites : lecture réelle jusqu'à la fin d'une playlist valide, passage à
  l'élément suivant, reprise après erreur, etc. Aucun essai avec lecture audio
  n'a été mené.
- Le rôle du port `3` reste inconnu : il pourrait servir pendant une lecture
  active, à un autre flux (par exemple un canal de données ou de contrôle), ou
  ne pas être utilisé par ce firmware dans le cadre des zones.
- Le port `1` n'a pas été nécessaire dans la séquence observée avec le port `2`
  seul, alors que des relevés antérieurs mentionnaient une session de contrôle
  sur le port `1`. Son rôle exact dans d'autres séquences reste à préciser.
- Les tentatives de session refusées sur les ports non liés ne sont pas
  visibles côté `demo-server` ; le port exact tenté par le meneur lors de
  l'échec B1 est déduit du contrôle B2 et des observations antérieures, pas
  d'une trace directe.

### Nettoyage

Après les deux phases, les serveurs HTTP et UDP et tous les `demo-server` sont
arrêtés, les zones de test sont libérées et les deux lecteurs réels sont
revenus à `STOPPED` avec une zone vide et leurs volumes inchangés (`38` pour le
meneur, `10` pour l'esclave). Aucune lecture audio n'a été déclenchée.

### Reproduire

```sh
# Phase A : meneur factice, esclave réel
cargo run -p demo-server -- \
  --device-id 00000000-0000-0000-0000-000000000064 --instance testnext04 \
  --name "Demo test4 next" \
  --time-server-ip 192.0.2.43 --time-server-port 11123
# dans la console du demo-server :
create net.allplay.MediaPlayer.i<deviceId de l'esclave>.<instance>
# envoyer un SlaveState avec un nextStream distinct, par exemple :
signal slave-state PLAYING http://192.0.2.43:8086/missing.m3u8 \
  40 <startTime> 0 http://192.0.2.43:8086/next.m3u8
signal slave-state STOPPED "" 41 0 0 ""

# Phase B : esclave factice limité au port 3
cargo run -p demo-server -- \
  --device-id 00000000-0000-0000-0000-000000000071 --instance testport3a \
  --name "Demo test4 port3" --media-ports 3 --link <nom de service du meneur>
# dans la console du demo-server :
join <nom de service du meneur>
# contrôle avec --media-ports 2 et une autre instance :
#   join <nom de service du meneur>
```

> Après l'arrêt du `demo-server`, libérer la zone distante du meneur réel avec
> une libération (`CreateZone([])`) sur son service média.

## Test 5 — Horloge `TIME`/`T2ME` et corrélation

**Objectif** : expliquer le choix entre `TIME` et `T2ME` et relier `startTime`
à l'horloge. Le test comporte une phase de corrélation pendant une lecture
réelle à volume `0`, puis une phase de réponse sélective du répondeur UDP avec
un meneur factice et l'esclave réel arrêté.

**Montage — phase A (corrélation en lecture réelle)** :

- Découverte fraîche des deux lecteurs réels ; le meneur réel et l'esclave réel
  sont arrêtés, volumes réglés à `0`, zones libérées.
- Un `demo-server` observateur est relié au meneur par `--link` et ajouté à la
  zone réelle par `join <service meneur> <base esclave réel>,<base factice>`
  (deviceId générique `…0082`, instance `test5obs`). Il reçoit les
  `SlaveState` du meneur.
- Le meneur réel lance une lecture réelle de sa playlist (`resume`). Le volume
  des deux lecteurs est remis à `0` après création de zone puis après
  `resume` (pendant `BUFFERING`) et vérifié à `0` à chacun des 24 relevés.
- Toutes les ~1 s, des requêtes UDP directes `TIME` et `T2ME` sont envoyées au
  port `11123` des deux lecteurs, en même temps que la lecture des `PlayState`
  et des volumes. Ces requêtes ne modifient pas les réponses des lecteurs.

**Montage — phase B (réponse sélective du répondeur)** :

- Un `demo-server` meneur factice (deviceIds génériques `…0100` à `…0109` et
  `…0200` à `…0203`, instances `test5*`) annonce l'adresse de test
  `192.0.2.43` et le port `11123` dans `SetZoneLead`. L'esclave réel est arrêté,
  à volume `0`, et libéré avant chaque cycle.
- Un répondeur UDP Python journalise chaque requête (préfixe, jeton, délai,
  action) et accepte ou ignore les requêtes selon cinq modes : `valid`
  (répond aux deux formes), `only_time`, `only_t2me`, `alternate` (une
  requête sur deux acceptée) et `alternate_burst` (toutes les requêtes d'une
  rafale acceptées, celles de l'autre ignorées). Chaque cycle crée une zone
  factice avec l'esclave réel, relève la forme demandée et le résultat de
  `SetZoneLead`, puis libère l'esclave.

### Résultats — phase A

**Volumes et lecture** : les 24 relevés et les contrôles après création de zone
et après `resume` donnent `volume = 0` sur les deux lecteurs. Le meneur est en
`BUFFERING` jusqu'à ~6,2 s après `resume`, puis en `PLAYING` à partir de
~7,4 s (position `526 ms`) ; sa position avance ensuite d'environ `1 s/s`.
L'esclave passe en `PLAYING` au même moment et sa position progresse au même
rythme.

**Horloges locales et commune** :

- Sur chaque lecteur, `TIME` correspond à `A / 1000` du même lecteur :
  écart médian `-2,4 ms` côté meneur (de `-10,9` à `-1,3 ms`) et `-2,0 ms`
  côté esclave (de `-13,1` à `-1,4 ms`) sur 24 relevés. L'écart résiduel est
  de l'ordre de la latence de mesure.
- `A` est une horloge locale en microsecondes, avec un décalage constant entre
  les deux lecteurs : `TIME_meneur - TIME_esclave` reste compris entre
  `594 741 155` et `594 741 165 ms` sur toute la campagne, et `A_meneur -
  A_esclave` donne le même écart en microsecondes. Soit
  `D ≈ 594 741 162 ms` l'écart `horloge meneur - horloge esclave`.
- `B` est une horloge commune en microsecondes : `B_meneur - B_esclave` reste
  entre `-13,9` et `-1,9 ms` (médiane `-2,7 ms`), et `B` avance de `21,07 s`
  sur une fenêtre de `21,07 s`. En revanche `B - A` est constant pour chaque
  lecteur mais diffère fortement de l'un à l'autre (`≈ 3,403×10^12 µs` côté
  meneur, `≈ 3,998×10^12 µs` côté esclave).
- Le champ ASCII de 17 octets suivi de NUL est identique sur les deux lecteurs
  et ressemble à une adresse MAC textuelle ; il est anonymisé ici. Son rôle
  n'est pas établi.

**`startTime` et position** :

- Le `demo-server` observateur reçoit les `SlaveState` du meneur réel :
  `STOPPED` initial, puis `PLAY_SYNCHRONIZING` à ~0,6 s et ~5,6 s après
  `resume` (`startTime = 0`), puis `PLAYING` à ~6,7 s avec
  `startTime = T0 = 732 027 673 ms`, répété toutes les ~5 s avec le même
  `startTime` et `currentPosition = 0`, puis `STOPPED` à ~24,7 s en conservant
  `T0`.
- `T0` est dans l'horloge locale du meneur, en millisecondes, du même ordre que
  `TIME` et `A / 1000`. Au moment de la réception du signal `PLAYING`, l'horloge
  du meneur interpolée vaut environ `732 027 344 ms` : `startTime` est donc
  placé environ `0,33 s` après l'émission du signal.
- Côté meneur, `horloge locale - position - startTime` a une médiane de
  `-65 ms` (moyenne `-80 ms`, extrêmes `-224` et `-57 ms`) sur les 18 relevés
  `PLAYING` : la position suit `horloge du meneur - startTime`, à la latence de
  mesure près (`player_cmd` interroge l'état après un aller-retour AllJoyn).
- Côté esclave, `horloge locale - position` a une médiane de
  `137 286 449 ms`, à comparer à `startTime - D = 137 286 511 ms`, soit le même
  écart médian de `-61 ms` (moyenne `-64 ms`). L'esclave utilise donc la même
  origine de lecture, convertie dans son horloge locale par le décalage `D`.
- Les positions brutes semblaient montrer l'esclave en avance de `112` à
  `288 ms`, mais les deux états sont lus successivement (l'esclave ~80 à
  `230 ms` après le meneur). Après correction de cet intervalle, l'écart
  `position esclave - position meneur` a une médiane de `-12 ms` (moyenne
  `-15 ms`, extrêmes `-166` et `+58 ms`) : les deux lecteurs suivent la même
  échéance.

### Résultats — phase B

| Mode du répondeur | Forme demandée | Requêtes observées | Résultat de `SetZoneLead` |
| --- | --- | --- | --- |
| `valid` (5 cycles) | `TIME`, `T2ME`, `T2ME`, `TIME`, `TIME` | ~28 à 30 requêtes par cycle, toutes de la même forme | succès en `0,25` à `0,30 s` |
| `only_time` | `TIME` | 30 requêtes, toutes acceptées | succès en `0,25 s` |
| `only_time` | `T2ME` | 50 requêtes ignorées, une toutes les ~`1,00 s` | échec `-1` après `50,1 s` |
| `only_t2me` | `T2ME` | 20 à 30 requêtes, toutes acceptées | succès en `0,25` à `0,30 s` |
| `only_t2me` | `TIME` | 50 requêtes ignorées, une toutes les ~`1,00 s` | échec après ~`58 s` (session fermée) |
| `alternate` | `TIME` et `T2ME` | ~20 requêtes, une sur deux acceptée | succès en ~`5,2` à `5,3 s` |
| `alternate_burst` | `TIME` et `T2ME` | ~19 à 23 requêtes, rafale acceptée ou ignorée | succès en ~`1,26` à `1,31 s` |

Observations complémentaires :

- Dans un cycle réussi, l'esclave envoie d'abord une rafale de 10 requêtes
  espacées d'environ `12 ms`, puis `SetZoneLead` répond après cette première
  rafale. D'autres rafales de 10 requêtes sont émises autour et après ce retour
  pendant environ une seconde (~30 requêtes au total dans la fenêtre observée),
  toujours avec la même forme.
- En cas de non-réponse, l'esclave répète la **même** forme toutes les ~`1 s`
  et ne bascule jamais vers l'autre (`TIME` ignoré ne déclenche pas de `T2ME`,
  et inversement).
- En mode `alternate`, chaque requête ignorée est retentée après ~`1 s`, puis
  la requête acceptée suivante permet d'avancer ; le succès est simplement
  retardé d'environ `5 s`. En mode `alternate_burst`, la première rafale
  ignorée est retentée après ~`1 s` puis acceptée en bloc.
- Pendant deux cycles `only_t2me` où `TIME` restait sans réponse, le nom
  unique du service média de l'esclave réel a changé (`LostAdvertisedName`
  puis `FoundAdvertisedName` sous un nouveau suffixe) et la session ouverte
  pour `SetZoneLead` a été perdue pendant l'attente (vers `23` à `35 s`) ; le
  meneur factice a finalement échoué vers `58 s` avec
  `connection closed before a reply arrived`. Ce phénomène n'a pas été observé
  dans le cycle `only_time` où `T2ME` restait sans réponse pendant `50 s`.

### Conclusion

- **`TIME` et `T2ME` désignent la même horloge locale** : `TIME` renvoie
  `A / 1000` en millisecondes, `T2ME` renvoie `A` en microsecondes, le champ
  ASCII de 17 octets et `B`, une horloge commune en microsecondes partagée par
  les deux lecteurs à quelques millisecondes près. `A` et `TIME` sont décalés
  d'une constante `D` entre les deux lecteurs.
- **`startTime` est une échéance dans l'horloge locale du meneur**, en
  millisecondes, légèrement en avance sur l'émission du `SlaveState PLAYING`.
  La position des deux lecteurs suit `horloge du meneur - startTime`, l'esclave
  convertissant l'échéance dans son horloge locale avec `D`.
- **Le choix entre `TIME` et `T2ME` est fait à chaque `SetZoneLead`** : un même
  lecteur arrêté peut choisir l'une ou l'autre forme d'un appel à l'autre. Une
  fois la forme choisie, l'esclave la conserve pendant toute la poignée de main
  et ne se replie pas sur l'autre en cas de non-réponse ; un répondeur doit
  donc gérer les deux formes. Une réponse valide prend ~`0,25 s`, une
  acceptation d'une requête sur deux ~`5 s`, et l'absence totale de réponse
  conduit à `-1` après ~`50 s` ou à la fermeture de session si le service média
  change de nom pendant l'attente.

### Points encore ouverts

- Ce qui détermine le choix entre `TIME` et `T2ME` (état interne, redémarrage,
  hasard, etc.) reste inconnu ; le choix est propre à chaque `SetZoneLead` et
  n'est pas modifié par le scénario arrêté/lecture.
- L'usage effectif de l'horloge commune `B` et du champ ASCII ressemblant à une
  adresse MAC n'est pas établi ; ces champs ne sont pas contrôlés à la
  réception, et la position observée s'explique déjà avec l'horloge locale `A`
  et `startTime`.
- L'écart résiduel d'environ `60 ms` entre la position et `horloge - startTime`
  est du même ordre que la latence des relevés `player_cmd` ; une mesure plus
  fine serait nécessaire pour savoir s'il existe un décalage interne réel.
- Le lien entre l'absence de réponse à `TIME` et la rotation du nom unique du
  service média de l'esclave (observée dans deux cycles longs) reste à
  confirmer ; il pourrait s'agir d'un redémarrage du service média ou d'un
  incident de session.
- Le cas `startTime = 0`, la reprise après pause et la répétition de `PLAYING`
  sont traités au test 6 ; les signaux de volume pendant une lecture réelle
  restent à tester (test 3).

### Nettoyage

Après la phase A, la lecture a été arrêtée, la zone réelle libérée et le
`demo-server` observateur arrêté. Après la phase B, le répondeur UDP et tous
les `demo-server` ont été arrêtés, les zones des deux lecteurs libérées et les
volumes restaurés à leurs valeurs d'origine (`38` pour le meneur, `10` pour
l'esclave). Les deux lecteurs réels sont revenus `STOPPED`, avec une zone vide
et des noms de service stables ; aucune lecture n'a été laissée à volume non
nul.

### Reproduire

```sh
# Phase A : observateur ajouté à la zone réelle
cargo run -p demo-server -- \
  --device-id 00000000-0000-0000-0000-000000000082 --instance test5obs \
  --name "Demo test5 observe" --capture-ports none \
  --link <nom de service du meneur>
# dans la console du demo-server :
#   join <nom de service du meneur> \
#     <base de l'esclave réel>,net.allplay.MediaPlayer.i00000000-0000-0000-0000-000000000082
# puis sur les lecteurs réels : set-volume 0 ; resume sur le meneur ;
# remettre set-volume 0 après resume et vérifier volume 0 pendant PLAYING.

# Phase B : meneur factice et répondeur UDP sélectif
cargo run -p demo-server -- \
  --device-id 00000000-0000-0000-0000-000000000090 --instance test5b01 \
  --name "Demo test5 horloge" --capture-ports none \
  --time-server-ip 192.0.2.43 --time-server-port 11123
# dans la console du demo-server :
#   create <nom de service de l'esclave réel>
# modes du répondeur : valid, only_time, only_t2me, alternate, alternate_burst
```

## Test 6 — `startTime` et position

**Objectif** : expliquer le cas `startTime = 0`, préciser la position pour un
`startTime` égal à l'horloge du meneur, passé ou futur, la répétition d'un
`SlaveState PLAYING` avec le même `startTime` ou une nouvelle valeur, et la
reprise après `PAUSED`. Tous les cas sont exécutés avec une **lecture réelle**
de l'esclave réel, à volume `0`.

**Montage** :

- Découverte fraîche des deux lecteurs réels ; les deux sont `STOPPED`, avec
  une zone vide chacun. Volumes de référence restaurés en fin de campagne :
  `38` pour le meneur réel, `10` pour l'esclave réel.
- Un `demo-server` meneur factice (deviceIds génériques
  `00000000-0000-0000-0000-000000000001` à
  `00000000-0000-0000-0000-000000000009`, instances `test6*`) annonce l'adresse de test `192.0.2.43` et le port `11123` dans
  `SetZoneLead`. L'esclave réel est le seul lecteur qui
  joue ; le meneur réel, inactif, est muet et réglé à volume `0`.
- Un serveur HTTP local sert une playlist statique de cinq segments FLAC de
  `4,911022 s` (`EXT-X-TIMESTAMP` croissants, `EXT-X-PLAYLIST-TYPE:ALLPLAY`,
  `EXT-X-TARGETDURATION:5`). Un répondeur UDP répond aux deux formes `TIME` et
  `T2ME` avec l'horloge de l'hôte.
- Pour chaque cas : nouvelle zone factice, `set-volume 0` sur l'esclave avant
  et après la création de zone, puis `SlaveState PLAYING` horodaté à partir de
  `t0`. La position est relevée toutes les ~100 ms avec `player_cmd watch`
  (qui n'imprime que les changements de `PlayState` ; une ligne unique peut
  donc couvrir une période où l'état et la position sont restés identiques).
- Le volume de l'esclave réel est vérifié en continu pendant toute la
  campagne : `309` échantillons, `0` alerte. Le meneur réel inactif remet son
  volume enregistré (`38`) après libération de la zone ; il a donc été maintenu
  muet en plus du volume `0`, et son muet a été vérifié à chaque contrôle.
  Aucune lecture n'a été laissée à volume non nul.

### Résultats

**Référence commune** : pour les cas à `startTime` non nul, la position suit
`horloge du meneur - startTime` à quelques millisecondes près après la latence
de démarrage. Le seuil de fin du premier segment est `4911 ms` ; avec cette
playlist statique non renouvelée, la position s'y fige puis `PlayState` passe
en `BUFFERING` environ `0,9` à `1,0 s` plus tard.

| Cas | `startTime` envoyé | Position initiale observée | Suite observée |
| --- | --- | --- | --- |
| `start_zero` | `0` | à ~`0,17 s` : `1 050 985 575 ms`, soit l'horloge de l'hôte ; à ~`0,31 s` : `159 ms` | progression ~`1 s/s` ; à ~`4,97 s` la position repasse de `4718` à `0`, puis remonte (`50`, `188`…) **sans `BUFFERING`** ; à `7,47 s` : `2421 ms` |
| `start_now` | horloge du meneur | à ~`0,28 s` : `244 ms` | progression ~`1 s/s` ; `4911 ms` à ~`5,09 s` ; `BUFFERING` à ~`5,97 s` |
| `start_minus_2000` | horloge - `2 s` | à ~`0,18 s` : `2013 ms` | `4911 ms` à ~`3,02 s` ; `BUFFERING` à ~`3,99 s` |
| `start_minus_5000` | horloge - `5 s` | à ~`0,17 s` : `5011 ms` | position figée à `5011 ms` ; `BUFFERING` à ~`2,18 s` |
| `start_plus_2000` | horloge + `2 s` | `PLAYING` à ~`0,26 s` avec `0 ms`, maintenu à `0` jusqu'à ~`2,0 s` | à ~`2,015 s` : `10 ms`, puis progression ~`1 s/s` ; `4911 ms` à ~`7,05 s` (fin d'observation à `7,6 s`, avant `BUFFERING`) |
| `repeat_same_start` | même `startTime` répété à `2,5 s` et `5,0 s` | à ~`0,40 s` : `376 ms` | progression continue à travers les répétitions (`2516 ms` à `2,53 s`, `4911 ms` à `5,00 s`) ; `BUFFERING` à ~`6,01 s` |
| `repeat_new_start` | nouveau `startTime` à `2,5 s` et `5,0 s` | à ~`0,25 s` : `240 ms` | progression jusqu'à `2440 ms` à `2,45 s` ; après la répétition à `2,5 s`, position figée/oscillant entre `2475` et `2522 ms` jusqu'à ~`7,49 s` ; à ~`7,62 s` elle reprend à `2611 ms` et suit `horloge - dernier startTime` (`2611` contre `2618`, `2727` contre `2732`, `2959` contre `2965`) ; aucun `BUFFERING` pendant `8 s` |
| `pause_resume_new_start` | `PLAYING`, `PAUSED` à `2,5 s` (`currentPosition = 2000`), `PLAYING` à `4,0 s` avec nouveau `startTime = horloge - 2 s` | `PAUSED` : `2518`, `2633`, `2716 ms` puis figée à `2716 ms` | reprise à ~`4,14 s` : `2487`, `2501`, `2481 ms` (~`0,4 s` de transitoire), puis à `4,55 s` `2545 ms` et progression alignée sur `horloge - nouveau startTime` (`-4` à `-14 ms` d'écart) |
| `pause_resume_same_start` | `PLAYING`, `PAUSED` à `2,5 s` (`currentPosition = 2000`), `PLAYING` à `4,0 s` avec le **même** `startTime` | `PAUSED` : `2535`, `2656`, `2716 ms` puis figée à `2716 ms` | reprise à ~`4,14 s` : `4132 ms`, alignée sur `horloge - startTime` d'origine (`-8 ms`), puis `4911 ms` à ~`5,04 s` ; la durée de pause et `currentPosition` ne sont pas utilisés |

Observations complémentaires :

- Dans les cas `start_now` et `repeat_same_start`, un bref `PAUSED` transitoire
  (`15 ms` et `11 ms`) a été observé avant le `PLAYING` ; il n'apparaît pas
  systématiquement dans les autres cas.
- Avec `startTime` futur, la playlist et les cinq segments sont téléchargés
  immédiatement après le signal (playlist ~`40 ms` après, dernier segment
  ~`1,45 s` après), alors que la position reste à `0` jusqu'à l'échéance. Dans
  les autres cas, le téléchargement initial est également complet en ~`1,5 s`
  et la playlist est ensuite réinterrogée toutes les ~`2,5 s`.
- Dans `repeat_new_start`, aucune nouvelle requête de segment ni aucun nouvel
  appel HTTP n'a lieu aux répétitions ; seuls les polls de playlist continuent.
  La position figée (~`2,5 s`) et sa reprise après ~`5 s` ne sont pas expliquées
  par les échanges observés.
- En `PAUSED` reçu pendant une lecture en cours, `currentPosition = 2000` n'est
  pas appliqué : la position continue brièvement sur sa lancée puis se fige à
  la position courante (`2716 ms`). Cela diffère du relevé du 20/12 où un
  `PAUSED` envoyé comme premier état reflétait `currentPosition = 2440` ; la
  différence entre un `PAUSED` initial et un `PAUSED` reçu en cours de lecture
  reste à préciser.
- Avec `startTime = 0`, la première réponse `PLAYING` contient une position
  transitoire égale à l'horloge courante (`horloge - 0`), puis la position
  retombe près de `0` au relevé suivant (~`135 ms` plus tard). Le lecteur
  enchaîne ensuite le segment suivant sans `BUFFERING`, contrairement aux
  `startTime` non nuls pour lesquels la playlist statique déclenche
  `BUFFERING` à la fin du premier segment.

### Conclusion

- **`startTime` est toujours une échéance absolue** dans l'horloge du meneur :
  `startTime = 0` n'est pas équivalent à « position 0 maintenant ». Il provoque
  d'abord une position transitoire `horloge - 0` (~`1,05×10^9 ms`), puis un
  démarrage près de `0` et un enchaînement des segments sans `BUFFERING`. Un
  meneur doit donc envoyer l'horloge courante (ou une échéance proche) pour
  démarrer à la position 0.
- **Un `startTime` futur maintient la position à `0`** tout en laissant le
  lecteur en `PLAYING` (et en préchargeant la playlist), puis la lecture
  démarre à l'échéance. Un `startTime` passé place la lecture à la position
  correspondante ; s'il est au-delà de la durée du premier segment, la position
  se fige au-delà de `4911 ms` puis passe en `BUFFERING`.
- **Répéter `PLAYING` avec le même `startTime` est idempotent** : la lecture
  continue sans réinitialisation. Avec un **nouveau** `startTime`, la position
  n'est pas remise à 0 : elle reste figée autour de `2,5 s` pendant ~`5 s`
  (oscillation de quelques dizaines de ms), puis reprend alignée sur le dernier
  `startTime`, sans `BUFFERING`. Ce comportement reste inexpliqué et à éviter
  pour un meneur.
- **La pause et la reprise reposent sur `startTime`, pas sur
  `currentPosition`** : un `PAUSED` reçu en cours de lecture fige la position
  courante sans appliquer `currentPosition`. À la reprise, un `startTime`
  inchangé donne une position égale au temps écoulé depuis l'échéance
  d'origine (la durée de pause est donc incluse), tandis qu'un nouveau
  `startTime` décale la lecture après un transitoire d'environ `0,4 s`.
- **La playlist statique de cinq segments déclenche toujours `BUFFERING` à la
  fin du premier segment** pour un `startTime` non nul, même si tous les
  segments ont été téléchargés. Le cas `startTime = 0` fait exception : la
  position repart à `0` à chaque fin de segment sans `BUFFERING` observé.

### Points encore ouverts

- La cause exacte de l'enchaînement sans `BUFFERING` avec `startTime = 0`, à
  l'inverse des `startTime` non nuls sur la même playlist statique, n'est pas
  établie.
- Le mécanisme de la position figée (~`2,5 s`, oscillation de quelques
  dizaines de ms) après un nouveau `startTime` en `PLAYING`, puis de sa reprise
  après ~`5 s`, reste inexpliqué. On ne sait pas si la valeur figée dépend de
  l'écart entre les `startTime` ou de la position au moment du signal.
- Le transitoire d'environ `0,4 s` après reprise avec un nouveau `startTime`
  (position autour de `2,5 s` avant alignement) n'est pas expliqué.
- La différence entre `currentPosition` reflété dans un `PAUSED` initial
  (relevé du 20/12) et ignoré dans un `PAUSED` reçu pendant `PLAYING` (ce test)
  reste à clarifier.
- Le bref état `PAUSED` transitoire observé avant `PLAYING` dans deux cas
  n'est pas systématique ; son origine (course interne, état résiduel) n'est
  pas établie.

### Nettoyage

Après chaque cas, le `demo-server`, le serveur HTTP, le répondeur UDP et le
`watch` ont été arrêtés, l'esclave réel libéré, et la zone vérifiée vide. En
fin de campagne, les zones des deux lecteurs sont vides, les deux lecteurs
sont `STOPPED`, les volumes sont restaurés à `38` (meneur) et `10` (esclave),
le muet du meneur est retiré et les noms de service média sont stables. Aucun
processus de test ne reste actif.

### Reproduire

```sh
# Meneur factice, serveur HTTP local et répondeur UDP TIME/T2ME
cargo run -p demo-server -- \
  --device-id 00000000-0000-0000-0000-0000000000a0 --instance test6a \
  --name "Demo test6 startTime" --capture-ports none \
  --time-server-ip 192.0.2.43 --time-server-port 11123
# dans la console du demo-server :
#   create <nom de service de l'esclave réel>
# sur les lecteurs réels : set-volume 0 ; (meneur réel inactif : mute + set-volume 0)
# puis, à chaque cas :
#   signal slave-state PLAYING http://192.0.2.43:8086/playlist.m3u8 1 <startTime> 0
#   signal slave-state PAUSED  http://192.0.2.43:8086/playlist.m3u8 2 <startTime> 2000
#   signal slave-state PLAYING http://192.0.2.43:8086/playlist.m3u8 3 <startTime> 0
# relevé toutes les ~100 ms :
#   player_cmd 127.0.0.1:9955 <service esclave> watch 8 100
# vérifier volume 0 sur l'esclave pendant toute la lecture.
```

## Test 7 — Playlist générée par un meneur factice

**Objectif** : établir les propriétés minimales d'une playlist de meneur avec
lecture réelle à volume `0` : segments de durées variées, renouvellement et
fenêtre glissante, alignements `EXT-X-TIMESTAMP` différents, et passage
`PLAY_SYNCHRONIZING` → `PLAYING` sans `BUFFERING` parasite pendant la lecture.

**Montage** :

- Découverte fraîche des deux lecteurs réels. L'un sert d'esclave réel
  (`STOPPED`, zone vide) ; l'autre, inactif, n'est pas manipulé au-delà de la
  vérification de son état et de son volume en fin de campagne. Volumes de
  référence restaurés : `36` pour l'esclave, `44` pour l'autre lecteur.
- Meneur factice `demo-server` avec des deviceIds génériques
  (`00000000-0000-0000-0000-000000000001` à `…0003`), des instances `test7*`,
  et l'adresse de test `192.0.2.43` au port `11123` dans `SetZoneLead`.
- Serveur HTTP local : playlists HLS/AllPlay et segments FLAC. Chaque segment
  est une tranche contiguë du même flux FLAC, avec les numéros de trame
  d'origine conservés et un `STREAMINFO` recalculé pour la tranche. Les
  segments disponibles durent de `1,985` à `4,911 s` (19 à 47 trames de
  `4 608` échantillons à `44,1 kHz`).
- Répondeur UDP `TIME`/`T2ME` avec l'horloge de l'hôte ; le meneur factice
  choisit la forme comme un vrai meneur. La campagne finale a observé `TIME`
  pour les cas 1 et 2 et `T2ME` pour le cas 3, sans corrélation avec le
  scénario.
- `startTime` est l'horloge locale du meneur (`S0`) en millisecondes ;
  `EXT-X-TIMESTAMP` est relatif en secondes (cas 1), absolu en millisecondes
  aligné sur `S0` (cas 2) ou absolu en secondes aligné sur `S0` (cas 3).
- Pour chaque cas : nouvelle zone factice, `set-volume 0` avant et après la
  création, puis `player_cmd watch` toutes les `100 ms` et contrôle continu du
  volume par interrogation toutes les ~`0,3 s` (avec réessais et remise
  immédiate à `0` en cas d'écart). Toutes les requêtes HTTP et les signaux
  sont journalisés.

### Résultats

Dans les trois cas, `PlayState` est passé de `STOPPED` à `PLAYING`, a progressé
régulièrement à ~`1 s/s` sans aucun `BUFFERING`, puis est revenu à `STOPPED`
au signal manuel. Aucun échec de lecture ni aucune alerte volume n'a été
relevé. Tous les segments ont été demandés une fois, avec un statut HTTP
`200` et une taille égale au fichier ; tous les tags de playlist écrits ont été
servis.

| Cas | Playlist et segments | Déroulé observé |
| --- | --- | --- |
| 1. `ajouts_durees_variees_rel_s_td4` | 10 segments contigus (trames `0..295`, total `30,929 s`), durées variées de `1,985` à `4,911 s` ; `TARGETDURATION:4` ; `MEDIA-SEQUENCE:0` fixe ; timestamps relatifs en secondes ; 8 fenêtres `[0,2]` à `[0,9]` ajoutées à `0 / 2,0 / 4,5 / 7,0 / 9,5 / 12,0 / 14,5 / 17,0 s` | `PLAYING` à ~`0,44 s` (position `268 ms`), progression continue jusqu'à `19 902 ms` à ~`20,05 s`, `STOPPED` à ~`20,31 s`. 17 requêtes de playlist (cadence ~`2,0 s` plus requêtes suivant chaque mise à jour) et 10 requêtes de segments. `TIME`. |
| 2. `glissante_durees_variees_abs_ms_td5` | 9 segments contigus (trames `0..285`, total `29,884 s`), durées variées de `1,985` à `4,911 s` ; `TARGETDURATION:5` ; `MEDIA-SEQUENCE` de `0` à `6` ; timestamps absolus en millisecondes alignés sur `S0` ; fenêtres glissantes `[0,2]` → `[6,8]` à `0 / 2,6 / 5,6 / 9,6 / 12,1 / 14,1 / 17,1 s` | `PLAYING` à ~`0,58 s` (position `413 ms`), progression continue jusqu'à `26 442 ms` à ~`26,60 s`, `STOPPED` à ~`26,86 s`. 17 requêtes de playlist (cadence ~`2,5 s` plus requêtes suivant les mises à jour) et 9 requêtes de segments. `TIME`. |
| 3. `sync_future_glissante_durees_variees_abs_s_td5` | 8 segments contigus (trames `0..247`, total `25,913 s`), durées variées de `1,985` à `4,911 s` ; `TARGETDURATION:5` ; `MEDIA-SEQUENCE` de `0` à `5` ; timestamps absolus en secondes alignés sur `S0` ; fenêtres `[0,2]` → `[5,7]` à `0 / 5,6 / 8,1 / 12,1 / 15,1 / 20,0 s` ; `PLAY_SYNCHRONIZING` à `t0`, puis `PLAYING` à `2,5 s` avec le même `startTime` | Pendant `PLAY_SYNCHRONIZING` : `BUFFERING` à ~`0,36 s` (position `0`), playlist et segments 0 à 2 téléchargés. `PLAYING` à ~`2,80 s` (position `157 ms`), progression continue jusqu'à `24 446 ms` à ~`27,08 s`, `STOPPED` à ~`27,32 s`, sans aucun `BUFFERING` après le passage en `PLAYING`. 16 requêtes de playlist et 8 requêtes de segments. `T2ME`. |

Observations complémentaires :

- Le renouvellement par ajout (cas 1) et la fenêtre glissante (cas 2 et 3)
  sont pris en compte sans interruption de lecture : le lecteur interroge la
  playlist selon la cadence `TARGETDURATION / 2`, émet une requête
  supplémentaire peu après chaque mise à jour (~`0,15` à `0,45 s`), puis
  télécharge une seule fois chaque nouveau segment. Les segments retirés de la
  fenêtre ne sont pas redemandés.
- Les fenêtres glissantes ont été construites pour conserver le segment en
  cours jusqu'à la fin de sa lecture avant de le retirer et d'ajouter le
  suivant. Aucun trou de position ni aucun `BUFFERING` n'a été observé aux
  frontières de segments pourtant de durées différentes.
- En cas 3, un seul intervalle de relevé de ~`0,56 s` (`16,09` → `16,65 s`) a
  sauté une ligne de `watch` sans changement d'état ; ce n'était pas un
  `BUFFERING`.
- Le volume de l'esclave réel est resté à `0` sur `241` échantillons
  (`88` pour le cas 1, `75` pour le cas 2, `78` pour le cas 3), avec `0`
  échec de lecture et `0` alerte.
- Lors d'un essai préliminaire, le volume de l'esclave est brièvement remonté
  à sa valeur enregistrée (`36`) environ `6,4 s` après le début d'une lecture,
  avant d'être immédiatement corrigé à `0` par la surveillance ; le phénomène
  ne s'est pas reproduit dans la campagne finale ci-dessus.

### Conclusion

- **Recette minimale vérifiée** : des segments FLAC contigus issus du même
  flux, aux numéros de trame continus depuis `0`, avec un `STREAMINFO`
  recalculé, peuvent être enchaînés dans une playlist AllPlay/HLS
  multi-segments à durées variées. Le lecteur interroge la playlist à
  `TARGETDURATION / 2`, récupère les nouveaux segments d'un renouvellement ou
  d'une fenêtre glissante et lit sans `BUFFERING` pendant toute la durée
  couverte par la playlist.
- **Fenêtre glissante** : retirer les segments terminés et incrémenter
  `EXT-X-MEDIA-SEQUENCE` n'interrompt pas la lecture ; chaque segment n'est
  téléchargé qu'une fois.
- **`PLAY_SYNCHRONIZING` → `PLAYING`** : le passage par `PLAY_SYNCHRONIZING`
  déclenche un `BUFFERING` initial pendant la préparation (comportement déjà
  observé), puis `PLAYING` démarre après le signal `PLAYING` et reste continu,
  sans `BUFFERING` supplémentaire, jusqu'à l'arrêt manuel.
- **`TIME`/`T2ME`** : les deux formes ont permis une lecture continue (cas 1 et
  2 en `TIME`, cas 3 en `T2ME`) ; aucune n'est nécessaire ni suffisante à elle
  seule pour expliquer le scénario.

### Points encore ouverts

- **Contrainte sur les trames FLAC** : lors des essais exploratoires,
  renuméroter chaque segment à partir de `0` (`0..N-1`) a provoqué des arrêts
  ou gels précoces, et un segment démarrant à une trame source non nulle
  (`350` ou `700`) a laissé la position figée près de `0`. Les segments
  contigus démarrant à la trame `0` avec numérotation d'origine ont fonctionné.
  Le mécanisme exact de cette contrainte du décodeur n'est pas établi.
- **Sémantique de `EXT-X-TIMESTAMP` et `EXTINF`** : les trois formes
  (relatives en secondes, absolues en ms, absolues en s) et des durées
  variables n'ont pas perturbé la lecture, mais celle-ci suit aussi la
  continuité réelle des trames FLAC. On ne peut donc pas attribuer la
  continuité à l'alignement des métadonnées seules ; la durée `EXTINF` n'a pas
  été distinguée de la durée réelle des trames dans ces essais.
- **Position au passage `PLAY_SYNCHRONIZING` → `PLAYING`** : avec
  `PLAY_SYNCHRONIZING` puis `PLAYING` reçu `2,5 s` plus tard et un `startTime`
  égal à l'horloge de `t0`, la position observée au démarrage est proche de `0`
  (`157 ms`) au lieu d'environ `2,5 s`. On ne sait pas si `startTime` est
  ignoré/réinitialisé lors de cette transition ou si le préchargement décale
  la référence.
- Un essai isolé avec un unique segment statique de 158 trames s'est arrêté en
  `BUFFERING` avec une position figée à `15 568 ms` (149 trames), alors qu'un
  flux de 250 trames a dépassé cette position ; la cause de cet arrêt
  n'est pas établie.
- L'origine de la remontée ponctuelle du volume à `36` lors de l'essai
  préliminaire reste inexpliquée.

### Nettoyage

Après chaque cas, le `demo-server`, le serveur HTTP, le répondeur UDP et le
`watch` ont été arrêtés, l'esclave réel libéré, et l'état vérifié. En fin de
campagne, l'esclave réel est revenu à `STOPPED` avec une zone vide et son
volume restauré à `36` ; l'autre lecteur, non manipulé, est resté `STOPPED` à
volume `44`. Aucun processus de test ne reste actif.

### Reproduire

```sh
# Meneur factice, serveur HTTP local et répondeur UDP TIME/T2ME
cargo run -p demo-server -- \
  --device-id 00000000-0000-0000-0000-000000000070 --instance test7a \
  --name "Demo test7 playlist" --capture-ports none \
  --time-server-ip 192.0.2.43 --time-server-port 11123
# dans la console du demo-server :
#   create <nom de service de l'esclave réel>
# sur l'esclave réel :
#   player_cmd 127.0.0.1:9955 <service esclave> set-volume 0
# playlist initiale (exemple, segments FLAC contigus de trames 0, 1, ...) :
#   #EXTM3U
#   #EXT-X-VERSION:3
#   #EXT-X-PLAYLIST-TYPE:ALLPLAY
#   #EXT-X-TARGETDURATION:4
#   #EXT-X-MEDIA-SEQUENCE:0
#   #EXT-X-TIMESTAMP:0.000000
#   #EXTINF:1.985306,
#   segment/0.flac
#   #EXT-X-TIMESTAMP:1.985306
#   #EXTINF:3.030204,
#   segment/1.flac
# cas 1/2 (départ direct) :
#   signal slave-state PLAYING http://192.0.2.43:8086/playlist.m3u8 1 <S0> 0
# cas 3 (synchronisation puis lecture 2,5 s plus tard) :
#   signal slave-state PLAY_SYNCHRONIZING http://192.0.2.43:8086/playlist.m3u8 1 <S0> 0
#   signal slave-state PLAYING http://192.0.2.43:8086/playlist.m3u8 2 <S0> 0
# puis à chaque cas :
#   player_cmd 127.0.0.1:9955 <service esclave> watch 28 100
# vérifier volume 0 sur l'esclave pendant toute la lecture.
```

## Test 8 — Changement de meneur

**Objectif** : observer un changement de meneur avec des lecteurs réels, d'abord
à l'arrêt. La phase en `PLAYING` prévue par le plan n'a pas été lancée : le
redémarrage en boucle du service média observé le 20/12 n'est toujours pas
expliqué, et une lecture réelle demande une confirmation explicite.

**Montage** :

- Découverte fraîche le 26/12/2026 : deux lecteurs réels joignables, tous deux
  `STOPPED`, dans des zones vides distinctes, volumes `44` pour le lecteur A
  (meneur initial) et `36` pour le lecteur B (esclave initial).
- Surveillance continue des noms uniques des services média par balayages de
  découverte de `5 s` en tâche de fond, et relevés séquentiels `state`,
  `volume` et `info` des deux lecteurs (environ toutes les `1,9 s`, les appels
  AllJoyn s'ajoutant au délai prévu d'une seconde). Aucune lecture audio,
  aucun réglage de volume et aucune manipulation physique n'ont été effectués.
- Phase A : meneur factice `demo-server` avec un deviceId synthétique
  (`00000000-0000-0000-0000-0000000000c8`), instance `test8a`, serveur de
  temps de test `192.0.2.43:11123` et répondeur UDP `TIME`/`T2ME` local
  répondant aux deux formes. Le meneur factice crée une zone locale et envoie
  `SetZoneLead` à l'esclave réel B, alors que B appartient déjà à une zone
  réelle créée par le lecteur A.
- Phase B : inversion entre les deux lecteurs réels. La zone réelle est créée
  par A avec B comme esclave ; puis B appelle `CreateZone` en désignant A
  comme esclave, sans meneur factice ni répondeur UDP.

### Résultats — phase A (meneur factice prenant l'esclave réel)

1. Zone réelle initiale `Z1` : `CreateZone` appelé sur A avec B comme esclave
   renvoie en ~`0,41 s` `Z1`, timestamp `9` pour A et `341` pour B. `info`
   montre sur A la liste `{B: 341}` et sur B le nom du meneur A (`DeviceId`
   sous forme de chaîne), tous deux `STOPPED` aux volumes `44` et `36`.
2. Prise de relais par le meneur factice : le `SetZoneLead` envoyé à B pendant
   la création de la zone factice renvoie le timestamp `342` en ~`0,26 s`
   (incrément local de B). Le meneur factice émet son `OnZoneChanged` avec
   `{B: 342}`.
3. Dès le premier relevé suivant, les lectures ne montrent plus la même zone :
   - B a quitté `Z1` pour la nouvelle zone `Z2` du meneur factice ; son
     timestamp est passé à `342` et son `info` désigne comme meneur le
     `DeviceId` du lecteur factice, tandis que son état reste `STOPPED` et son
     volume `36`.
   - A est resté dans `Z1` avec le même identifiant de zone ; sa liste
     d'esclaves est devenue vide et son timestamp est passé de `9` à `10`. Il
     est resté `STOPPED`, volume `44`, sans être prévenu par un signal
     observable de notre côté.
4. Pendant `75 s` (`39` relevés), B est resté dans `Z2` avec le meneur
   factice comme seul meneur désigné, sans erreur d'appel, sans variation de
   volume et sans changement de nom unique des services média de A ou B. Les
   balayages de découverte ont vu le meneur factice comme un lecteur
   supplémentaire pendant la zone factice.
5. Requêtes UDP observées par le répondeur : `1 250` requêtes `T2ME`
   (`125` rafales de `10` requêtes espacées d'environ `11,6 ms`, pauses
   d'environ `0,502 s`) envoyées par B à partir de l'appel `SetZoneLead`
   (premier datagramme avant même le retour enregistré de l'appel), sans aucun
   `SlaveState` émis par le meneur factice, et pendant `~76 s` jusqu'à l'arrêt
   du meneur factice. Le répondeur a été arrêté en même temps que le meneur
   factice, donc aucune requête n'a été relevée après cet arrêt. Cela confirme
   qu'à l'arrêt le choix s'est porté sur `T2ME` et que la synchronisation se
   poursuit sans lecture.
6. Arrêt du meneur factice : `~15 s` plus tard (`8` relevés), B était toujours
   dans `Z2` et désignait le `DeviceId` du meneur factice ; son état restait
   `STOPPED`, volume `36`. A restait dans `Z1` vide, `STOPPED`, volume `44`.
   Aucune rotation de nom, aucun retour automatique de B et aucun redémarrage
   n'ont été observés pendant cette fenêtre. Le lecteur factice a disparu de
   la découverte après son arrêt.
7. Libération : `release` sur A puis sur B les a ramenés dans deux zones vides
   distinctes (`STOPPED`, volumes `44` et `36`, noms uniques inchangés).

### Résultats — phase B (inversion entre deux lecteurs réels)

1. Zone réelle `Z3` créée par A avec B comme esclave : `CreateZone` renvoie en
   ~`0,49 s` `Z3`, timestamps `12` pour A et `344` pour B ; les deux lecteurs
   sont `STOPPED`, volumes `44` et `36`.
2. Inversion : `CreateZone` appelé sur B avec A comme esclave réussit en
   ~`0,60 s` et renvoie une nouvelle zone `Z4`, timestamp `345` pour B et
   `13` pour A. `info` montre ensuite, pour les deux lecteurs, la même zone
   `Z4` : B est meneur avec la liste `{A: 13}` et A est esclave avec le
   `DeviceId` de B comme meneur. Les deux restent `STOPPED`, volumes `36` et
   `44`.
3. Pendant `60 s` (`30` relevés), les deux lecteurs sont restés dans `Z4` avec
   les mêmes rôles, états, volumes et noms uniques, sans erreur d'appel.
4. Un seul balayage de découverte (fenêtre de `5 s`, environ `22` à `27 s`
   après l'inversion) n'a pas trouvé B et a affiché A comme orphelin ; le
   balayage suivant a retrouvé B avec exactement le même nom unique, et tous
   les relevés `state`/`volume`/`info` de B effectués pendant cet intervalle
   ont répondu avec ce nom. Il s'agit donc d'une absence transitoire de la
   découverte, sans rotation de nom ni perte d'accessibilité observée.
5. Libération : `release` sur les deux lecteurs les a ramenés dans deux zones
   vides distinctes, `STOPPED`, volumes `44` et `36`, noms uniques inchangés.

### Conclusion

- **À l'arrêt, un meneur factice peut détacher un esclave réel de sa zone** :
  `CreateZone` locale du meneur factice puis `SetZoneLead` à l'esclave suffit ;
  l'esclave passe dans la nouvelle zone du meneur factice avec un timestamp
  local incrémenté de `1` et le `DeviceId` du meneur factice comme meneur.
  L'ancien meneur réel conserve son identifiant de zone, voit sa liste
  d'esclaves vidée et son timestamp augmenter de `1`, sans changement de nom de
  service.
- **Inversion réelle** : `CreateZone` appelé sur l'ancien esclave avec l'ancien
  meneur comme esclave crée une nouvelle zone commune aux deux lecteurs et
  inverse leurs rôles en ~`0,6 s`, sans lecture ni changement de volume.
- **Pas de dégradation observée à l'arrêt** : dans les deux phases, les
  services média sont restés joignables sous les mêmes noms uniques, les
  lecteurs sont restés `STOPPED`, les volumes (`44` et `36`) n'ont pas varié et
  aucun redémarrage en boucle n'est apparu.
- **Meneur factice arrêté** : B est resté rattaché à la zone et au `DeviceId`
  du meneur factice pendant les `~15 s` observées, sans reprise automatique ni
  rotation de nom.
- **Synchronisation UDP** : `T2ME` a été émis dès `SetZoneLead` et a continué
  en rafales régulières tout en restant `STOPPED`, jusqu'à l'arrêt du meneur
  factice (répondeur arrêté en même temps) ; le choix entre `TIME` et `T2ME`
  reste inexpliqué.

### Points encore ouverts

- **Durée de vie d'un esclave orphelin** : on ne sait pas combien de temps B
  reste rattaché à un meneur factice disparu au-delà des `~15 s` observées, ni
  s'il finit par être évincé, revenir à une zone autonome ou provoquer une
  rotation de son nom de service.
- **Mise à jour de l'ancien meneur** : le mécanisme par lequel A a vidé sa
  liste d'esclaves et incrémenté son timestamp lors du départ de B n'a pas été
  observé directement (échange entre lecteurs non snifferable en unicast).
- **Absence transitoire dans la découverte** : un balayage de `5 s` n'a pas
  trouvé B en phase B alors que ses appels répondaient et que son nom unique
  était inchangé au balayage suivant ; la cause (annonce AllJoyn, fenêtre de
  découverte, charge des appels) n'est pas établie.
- **Phase en `PLAYING`** : non exécutée ; elle reste bloquée tant que le
  redémarrage en boucle du service média observé le 20/12 n'est pas compris et
  qu'aucune confirmation explicite n'a été donnée pour une lecture réelle.

### Nettoyage

Après chaque phase, le meneur factice, le répondeur UDP, la surveillance et
les éventuels processus de test ont été arrêtés, les zones libérées et l'état
vérifié : les deux lecteurs sont revenus dans des zones vides distinctes,
`STOPPED`, volumes `44` et `36` inchangés, avec les mêmes noms uniques de
service qu'au début de la campagne. Une découverte finale a confirmé l'absence
d'orphelin, de zone avec membre et de processus de test résiduel. Aucune
manipulation physique n'a été nécessaire.

### Reproduire

```sh
# Découverte fraîche et surveillance des noms de service
cargo run -q --example discover_zones -- 127.0.0.1:9955 5

# Phase A : zone réelle A -> B, puis meneur factice prenant B
player_cmd 127.0.0.1:9955 <service A> create <base de B>
cargo run -p demo-server -- \
  --device-id 00000000-0000-0000-0000-0000000000c8 --instance test8a \
  --name "Demo test8 relais" --capture-ports none \
  --time-server-ip 192.0.2.43 --time-server-port 11123
# avec un répondeur UDP local répondant TIME et T2ME sur le port 11123 :
# dans la console du demo-server :
#   create <service B>
# surveiller state/volume/info de A et B, puis arrêter le demo-server,
# observer encore ~15 s et libérer les zones :
player_cmd 127.0.0.1:9955 <service A> release
player_cmd 127.0.0.1:9955 <service B> release

# Phase B : inversion entre lecteurs réels
player_cmd 127.0.0.1:9955 <service A> create <base de B>
player_cmd 127.0.0.1:9955 <service B> create <base de A>
# surveiller state/volume/info des deux lecteurs pendant ~60 s, puis :
player_cmd 127.0.0.1:9955 <service A> release
player_cmd 127.0.0.1:9955 <service B> release
```
