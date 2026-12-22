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
| 5 | Horloge `TIME`/`T2ME` et corrélation | À faire | — |
| 6 | `startTime` et position | À faire | — |
| 7 | Playlist générée par un meneur factice | À faire | — |
| 8 | Changement de meneur | À faire | — |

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

