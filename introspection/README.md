# Données d'introspection du device AllPlay

Ces fichiers XML ont été relevés sur un vrai device AllPlay, via le routeur
AllJoyn local (`127.0.0.1:9955`) et l'exemple `alljoyn_console` de
`rs-alljoyn`.

- Date du relevé : 1er décembre 2026
- Device : deux endpoints AllJoyn, `:P3El7d6Y.5` (port de session 1000) et
  `:P3El7d6Y.6` (port de session 1)
- Méthode utilisée : `org.freedesktop.DBus.Introspectable.Introspect`

Chaque endpoint expose plusieurs objets AllJoyn ; l'arborescence reprend donc
les chemins d'objet annoncés par `About`, avec un fichier XML par objet :

```
port-1000/                       # endpoint :P3El7d6Y.5 (session port 1000)
├── About.xml
├── About/DeviceIcon.xml
├── Config.xml
├── Onboarding.xml
└── net/allplay/
    ├── Firmware.xml
    └── mcu_system.xml

port-1/                          # endpoint :P3El7d6Y.6 (session port 1)
├── About.xml
└── net/allplay/MediaPlayer.xml
```

Les XML sont conservés tels que renvoyés par le device, sans déclaration XML
ni DTD locale.
