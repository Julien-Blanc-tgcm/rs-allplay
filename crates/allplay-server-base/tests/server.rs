// SPDX-License-Identifier: BSL-1.0
//! Tests d'intégration des services média et système.
//!
//! Les messages AllJoyn sont fabriqués à la main puis injectés dans les
//! services, qui répondent sur un flux en mémoire. Cela vérifie à la fois
//! l'introspection générée, le décodage des arguments, la répartition
//! multi-interfaces et le routage multi-objets, sans routeur ni device réel.

use std::sync::Mutex;

use allplay_server_base::alljoyn::names::{
    DBUS_ERROR_UNKNOWN_INTERFACE, DBUS_ERROR_UNKNOWN_METHOD, DBUS_INTROSPECTABLE_SERVICE,
    DBUS_PROPERTIES_SERVICE,
};
use allplay_server_base::alljoyn::{
    encode_body, read_message, Endian, HeaderField, Message, MessageType, SignatureType, Value,
    HEADER_FIELD_ERROR_NAME, HEADER_FIELD_INTERFACE, HEADER_FIELD_MEMBER, HEADER_FIELD_PATH,
    HEADER_FIELD_SIGNATURE, MESSAGE_VERSION,
};
use allplay_server_base::allplay_client_base::constants::{
    BLUETOOTH_CONTROL_INTERFACE, FIRMWARE_INTERFACE, FIRMWARE_PATH, MCU_INTERFACE,
    MCU_SYSTEM_INTERFACE, MCU_SYSTEM_PATH, MEDIA_PLAYER_INTERFACE, MEDIA_PLAYER_PATH,
    VOLUME_INTERFACE, ZONE_MANAGER_INTERFACE,
};
use allplay_server_base::system::{FIRMWARE_INTERFACES, MCU_SYSTEM_INTERFACES};
use allplay_server_base::{
    BluetoothControlHandler, FirmwareHandler, HandlerResult, McuHandler, McuSystemHandler,
    MediaPlayerHandler, MediaPlayerService, ServiceError, SystemService, VolumeHandler,
    ZoneManagerHandler,
};

/// Handler de test qui enregistre les appels reçus.
#[derive(Default)]
struct Device {
    played: Mutex<Option<(i32, i64, bool)>>,
    volume: Mutex<i16>,
    mute: Mutex<bool>,
    auto_update: Mutex<bool>,
    wifi: Mutex<Option<(String, String)>>,
    bluetooth_enabled: Mutex<bool>,
}

impl MediaPlayerHandler for Device {
    async fn play(
        &self,
        item_index: i32,
        start_position_msecs: i64,
        pause_state_only: bool,
    ) -> HandlerResult<()> {
        *self.played.lock().expect("played mutex") =
            Some((item_index, start_position_msecs, pause_state_only));
        Ok(())
    }

    async fn version(&self) -> HandlerResult<u16> {
        Ok(1)
    }
}

impl ZoneManagerHandler for Device {}
impl McuHandler for Device {}

impl VolumeHandler for Device {
    async fn volume(&self) -> HandlerResult<i16> {
        Ok(*self.volume.lock().expect("volume mutex"))
    }

    async fn set_volume(&self, volume: i16) -> HandlerResult<()> {
        *self.volume.lock().expect("volume mutex") = volume;
        Ok(())
    }

    async fn mute(&self) -> HandlerResult<bool> {
        Ok(*self.mute.lock().expect("mute mutex"))
    }

    async fn set_mute(&self, muted: bool) -> HandlerResult<()> {
        *self.mute.lock().expect("mute mutex") = muted;
        Ok(())
    }
}

impl FirmwareHandler for Device {
    async fn check(&self) -> HandlerResult<(bool, String, String)> {
        Ok((
            true,
            "1.2.3".to_owned(),
            "https://example.invalid/fw".to_owned(),
        ))
    }

    async fn auto_update(&self) -> HandlerResult<bool> {
        Ok(*self.auto_update.lock().expect("auto update mutex"))
    }

    async fn set_auto_update(&self, enabled: bool) -> HandlerResult<()> {
        *self.auto_update.lock().expect("auto update mutex") = enabled;
        Ok(())
    }
}

impl McuSystemHandler for Device {
    async fn connect_wifi(&self, ssid: String, password: String) -> HandlerResult<()> {
        *self.wifi.lock().expect("wifi mutex") = Some((ssid, password));
        Ok(())
    }
}

impl BluetoothControlHandler for Device {
    async fn enabled(&self) -> HandlerResult<bool> {
        Ok(*self.bluetooth_enabled.lock().expect("bluetooth mutex"))
    }

    async fn set_enabled(&self, enabled: bool) -> HandlerResult<()> {
        *self.bluetooth_enabled.lock().expect("bluetooth mutex") = enabled;
        Ok(())
    }
}

fn call(
    path: &str,
    interface: &str,
    member: &str,
    signature: &str,
    arguments: &[Value],
) -> Message {
    Message {
        endian: Endian::Little,
        message_type: MessageType::MethodCall,
        flags: 0,
        version: MESSAGE_VERSION,
        serial: 1,
        fields: vec![
            HeaderField::Path(path.to_owned()),
            HeaderField::Interface(interface.to_owned()),
            HeaderField::Member(member.to_owned()),
            HeaderField::Sender(":client.1".to_owned()),
            HeaderField::Signature(signature.to_owned()),
        ],
        body: encode_body(Endian::Little, signature, arguments).expect("encode body"),
    }
}

fn properties(path: &str, member: &str, signature: &str, arguments: &[Value]) -> Message {
    call(path, DBUS_PROPERTIES_SERVICE, member, signature, arguments)
}

fn variant(signature: SignatureType, value: Value) -> Value {
    Value::Variant {
        signature,
        value: Box::new(value),
    }
}

fn error_name(message: &Message) -> Option<&str> {
    match message.field(HEADER_FIELD_ERROR_NAME) {
        Some(HeaderField::ErrorName(name)) => Some(name.as_str()),
        _ => None,
    }
}

async fn bus_with_duplex() -> (
    allplay_server_base::alljoyn::BusAttachment,
    tokio::io::DuplexStream,
) {
    let (client, server) = tokio::io::duplex(64 * 1024);
    let bus = allplay_server_base::alljoyn::BusAttachment::new();
    bus.connect_stream(client).await.expect("connect bus");
    (bus, server)
}

#[test]
fn media_introspection_groups_the_four_interfaces() {
    let service = MediaPlayerService::new(Device::default());
    let xml = service.alljoyn_introspection_xml();

    assert!(xml.starts_with(&format!("<node name=\"{MEDIA_PLAYER_PATH}\">")));
    assert!(xml.ends_with("</node>"));
    assert_eq!(
        xml.matches("org.freedesktop.DBus.Introspectable").count(),
        1
    );
    for interface in [
        MEDIA_PLAYER_INTERFACE,
        ZONE_MANAGER_INTERFACE,
        MCU_INTERFACE,
        VOLUME_INTERFACE,
    ] {
        assert!(
            xml.contains(&format!("<interface name=\"{interface}\">")),
            "interface absente : {interface}"
        );
    }

    // Noms d'arguments tels qu'ils figurent dans `introspection/`.
    assert!(xml.contains(
        "<method name=\"Play\"><arg name=\"itemIndex\" type=\"i\" direction=\"in\"/><arg name=\"startPositionMsecs\" type=\"x\" direction=\"in\"/><arg name=\"pauseStateOnly\" type=\"b\" direction=\"in\"/>"
    ));
    assert!(xml.contains(
        "<method name=\"GetPlayerInfo\"><arg name=\"displayName\" type=\"s\" direction=\"out\"/><arg name=\"capabilities\" type=\"as\" direction=\"out\"/><arg name=\"maximumVolume\" type=\"i\" direction=\"out\"/><arg name=\"zoneInfo\" type=\"(siv)\" direction=\"out\"/>"
    ));
    assert!(xml.contains(
        "<method name=\"CreateZone\"><arg name=\"slaves\" type=\"as\" direction=\"in\"/><arg name=\"zoneId\" type=\"s\" direction=\"out\"/><arg name=\"timestamp\" type=\"i\" direction=\"out\"/><arg name=\"slaves\" type=\"a{si}\" direction=\"out\"/>"
    ));

    // Les quatre interfaces déclarent une propriété `Version` du même nom.
    assert_eq!(
        xml.matches("<property name=\"Version\" type=\"q\" access=\"read\"/>")
            .count(),
        4
    );
    assert!(xml.contains("<property name=\"Volume\" type=\"n\" access=\"readwrite\"/>"));
    assert!(xml.contains("<property name=\"LoopMode\" type=\"s\" access=\"readwrite\"/>"));

    // Les signaux sans argument sont complétés à la main.
    assert!(xml.contains("<signal name=\"EndOfPlayback\"></signal>"));
    assert!(xml.contains("<signal name=\"PlaylistChanged\"></signal>"));
    assert!(xml.contains("<signal name=\"SlaveOutOfData\"></signal>"));
    assert!(xml.contains(
        "<signal name=\"PlayStateChanged\"><arg name=\"state\" type=\"(sxuuuiia(ssssxsssa{ss}a{sv}v))\"/>"
    ));
}

#[test]
fn media_introspection_lists_every_declared_member() {
    let xml = MediaPlayerService::new(Device::default()).alljoyn_introspection_xml();

    for member in [
        "ForcedPrevious",
        "GetPlayerInfo",
        "GetPlaylist",
        "GetPlaylistInfo",
        "Next",
        "Pause",
        "Play",
        "Previous",
        "Resume",
        "SetPosition",
        "Stop",
        "UpdatePlaylist",
        "CreateZone",
        "SetZoneLead",
        "AdvanceLoopMode",
        "GetCurrentItemUrl",
        "PlayItem",
        "SetExternalSource",
        "ToggleShuffleMode",
        "AdjustVolume",
        "AdjustVolumePercent",
    ] {
        assert!(
            xml.contains(&format!("<method name=\"{member}\"")),
            "méthode absente : {member}"
        );
    }

    for signal in [
        "EnabledControlsChanged",
        "EndOfPlayback",
        "InterruptibleChanged",
        "LoopModeChanged",
        "OnPlaybackError",
        "PlayStateChanged",
        "PlaylistChanged",
        "ShuffleModeChanged",
        "EnabledChanged",
        "OnZoneChanged",
        "PlayerReady",
        "SlaveOutOfData",
        "SlaveState",
        "MuteChanged",
        "VolumeChanged",
    ] {
        assert!(
            xml.contains(&format!("<signal name=\"{signal}\"")),
            "signal absent : {signal}"
        );
    }

    for property in [
        "EnabledControls",
        "Interruptible",
        "LoopMode",
        "PlayState",
        "ShuffleMode",
        "Enabled",
        "Mute",
        "Volume",
        "VolumeRange",
    ] {
        assert!(
            xml.contains(&format!("<property name=\"{property}\"")),
            "propriété absente : {property}"
        );
    }
}

#[test]
fn system_introspection_covers_both_objects() {
    let service = SystemService::new(Device::default());

    let firmware = service
        .introspection_xml(FIRMWARE_PATH)
        .expect("firmware exporté");
    assert!(firmware.contains(&format!("<interface name=\"{FIRMWARE_INTERFACE}\">")));
    assert!(firmware.contains(
        "<method name=\"Check\"><arg name=\"avail\" type=\"b\" direction=\"out\"/><arg name=\"version\" type=\"s\" direction=\"out\"/><arg name=\"url\" type=\"s\" direction=\"out\"/>"
    ));
    assert!(firmware.contains(
        "<method name=\"Update\"><annotation name=\"org.freedesktop.DBus.Method.NoReply\" value=\"true\"/></method>"
    ));
    assert!(firmware.contains(
        "<method name=\"UpdateFromURL\"><arg name=\"url\" type=\"s\" direction=\"in\"/><annotation name=\"org.freedesktop.DBus.Method.NoReply\" value=\"true\"/></method>"
    ));
    assert!(firmware.contains("<property name=\"UpdateStatus\" type=\"(idb)\" access=\"read\"/>"));
    assert!(firmware.contains("<signal name=\"StartMcuUpdate\"></signal>"));
    assert!(firmware.contains("<signal name=\"UpdateAvailable\"><arg name=\"version\" type=\"s\"/><arg name=\"url\" type=\"s\"/>"));

    let system = service
        .introspection_xml(MCU_SYSTEM_PATH)
        .expect("système exporté");
    assert_eq!(
        system
            .matches("org.freedesktop.DBus.Introspectable")
            .count(),
        1
    );
    assert!(system.contains(&format!("<interface name=\"{MCU_SYSTEM_INTERFACE}\">")));
    assert!(system.contains(&format!(
        "<interface name=\"{BLUETOOTH_CONTROL_INTERFACE}\">"
    )));
    assert!(
        system.contains("<property name=\"NetworkInfo\" type=\"(iayayayaysy)\" access=\"read\"/>")
    );
    assert!(
        system.contains("<property name=\"NetworkInfo2\" type=\"a(iyayaysyi)\" access=\"read\"/>")
    );
    assert!(system.contains("<signal name=\"PasswordChanged\"></signal>"));
    assert!(system.contains("<signal name=\"RebootStarted\"></signal>"));
    assert!(system.contains("<property name=\"Enabled\" type=\"b\" access=\"readwrite\"/>"));

    assert!(service.introspection_xml("/net/allplay/unknown").is_none());
}

#[tokio::test]
async fn media_dispatch_decodes_method_arguments() {
    let (bus, mut server) = bus_with_duplex().await;
    let service = MediaPlayerService::new(Device::default());

    let request = call(
        MEDIA_PLAYER_PATH,
        MEDIA_PLAYER_INTERFACE,
        "Play",
        "ixb",
        &[Value::Int32(3), Value::Int64(1_500), Value::Boolean(true)],
    );
    assert!(service.dispatch_alljoyn(&bus, &request).await.unwrap());

    let reply = read_message(&mut server).await.unwrap();
    assert_eq!(reply.message_type, MessageType::MethodReturn);
    assert_eq!(
        *service.handler().played.lock().expect("played mutex"),
        Some((3, 1_500, true))
    );
    bus.disconnect().await;
}

#[tokio::test]
async fn media_dispatch_routes_properties_per_interface() {
    let (bus, mut server) = bus_with_duplex().await;
    let service = MediaPlayerService::new(Device::default());

    let set = properties(
        MEDIA_PLAYER_PATH,
        "Set",
        "ssv",
        &[
            Value::String(VOLUME_INTERFACE.to_owned()),
            Value::String("Volume".to_owned()),
            variant(SignatureType::Int16, Value::Int16(42)),
        ],
    );
    assert!(service.dispatch_alljoyn(&bus, &set).await.unwrap());
    let reply = read_message(&mut server).await.unwrap();
    assert_eq!(reply.message_type, MessageType::MethodReturn);
    assert_eq!(*service.handler().volume.lock().expect("volume mutex"), 42);

    let get = properties(
        MEDIA_PLAYER_PATH,
        "Get",
        "ss",
        &[
            Value::String(VOLUME_INTERFACE.to_owned()),
            Value::String("Volume".to_owned()),
        ],
    );
    assert!(service.dispatch_alljoyn(&bus, &get).await.unwrap());
    let reply = read_message(&mut server).await.unwrap();
    assert_eq!(
        reply.field(HEADER_FIELD_SIGNATURE),
        Some(&HeaderField::Signature("v".to_owned()))
    );
    assert_eq!(
        reply.decode_body().unwrap(),
        [variant(SignatureType::Int16, Value::Int16(42))]
    );
    bus.disconnect().await;
}

#[tokio::test]
async fn media_dispatch_rejects_unknown_interface_and_foreign_path() {
    let (bus, mut server) = bus_with_duplex().await;
    let service = MediaPlayerService::new(Device::default());

    let unknown_interface = call(MEDIA_PLAYER_PATH, "net.allplay.Unknown", "Do", "", &[]);
    assert!(service
        .dispatch_alljoyn(&bus, &unknown_interface)
        .await
        .unwrap());
    let reply = read_message(&mut server).await.unwrap();
    assert_eq!(error_name(&reply), Some(DBUS_ERROR_UNKNOWN_INTERFACE));

    let unknown_member = call(MEDIA_PLAYER_PATH, MEDIA_PLAYER_INTERFACE, "Do", "", &[]);
    assert!(service
        .dispatch_alljoyn(&bus, &unknown_member)
        .await
        .unwrap());
    let reply = read_message(&mut server).await.unwrap();
    assert_eq!(error_name(&reply), Some(DBUS_ERROR_UNKNOWN_METHOD));

    let foreign = call(
        "/net/allplay/Other",
        MEDIA_PLAYER_INTERFACE,
        "Stop",
        "",
        &[],
    );
    assert!(!service.dispatch_alljoyn(&bus, &foreign).await.unwrap());
    bus.disconnect().await;
}

#[tokio::test]
async fn media_introspection_reply_is_the_grouped_document() {
    let (bus, mut server) = bus_with_duplex().await;
    let service = MediaPlayerService::new(Device::default());
    let expected = service.alljoyn_introspection_xml();

    let request = call(
        MEDIA_PLAYER_PATH,
        DBUS_INTROSPECTABLE_SERVICE,
        "Introspect",
        "",
        &[],
    );
    assert!(service.dispatch_alljoyn(&bus, &request).await.unwrap());
    let reply = read_message(&mut server).await.unwrap();
    assert_eq!(reply.decode_body().unwrap(), [Value::String(expected)]);
    bus.disconnect().await;
}

#[tokio::test]
async fn default_handler_reports_not_supported() {
    let (bus, mut server) = bus_with_duplex().await;
    let service = MediaPlayerService::new(Device::default());

    let request = call(
        MEDIA_PLAYER_PATH,
        MEDIA_PLAYER_INTERFACE,
        "GetPlaylist",
        "",
        &[],
    );
    assert!(service.dispatch_alljoyn(&bus, &request).await.unwrap());
    let reply = read_message(&mut server).await.unwrap();
    let body = reply.decode_body().unwrap();
    let [Value::String(message)] = body.as_slice() else {
        panic!("réponse d'erreur inattendue : {body:?}");
    };
    assert!(message.contains("MediaPlayer.GetPlaylist"));
    assert!(message.contains("n'est pas implémenté"));
    bus.disconnect().await;
}

#[tokio::test]
async fn system_dispatch_routes_both_objects() {
    let (bus, mut server) = bus_with_duplex().await;
    let service = SystemService::new(Device::default());

    let check = call(FIRMWARE_PATH, FIRMWARE_INTERFACE, "Check", "", &[]);
    assert!(service.dispatch_alljoyn(&bus, &check).await.unwrap());
    let reply = read_message(&mut server).await.unwrap();
    assert_eq!(
        reply.decode_body().unwrap(),
        [
            Value::Boolean(true),
            Value::String("1.2.3".to_owned()),
            Value::String("https://example.invalid/fw".to_owned()),
        ]
    );

    let connect = call(
        MCU_SYSTEM_PATH,
        MCU_SYSTEM_INTERFACE,
        "ConnectWiFi",
        "ss",
        &[
            Value::String("example-network".to_owned()),
            Value::String("secret".to_owned()),
        ],
    );
    assert!(service.dispatch_alljoyn(&bus, &connect).await.unwrap());
    let reply = read_message(&mut server).await.unwrap();
    assert_eq!(reply.message_type, MessageType::MethodReturn);
    assert_eq!(
        service.handler().wifi.lock().expect("wifi mutex").clone(),
        Some(("example-network".to_owned(), "secret".to_owned()))
    );

    let foreign = call(
        "/net/allplay/Other",
        MCU_SYSTEM_INTERFACE,
        "Shutdown",
        "",
        &[],
    );
    assert!(!service.dispatch_alljoyn(&bus, &foreign).await.unwrap());
    bus.disconnect().await;
}

#[tokio::test]
async fn system_dispatch_uses_the_object_to_resolve_properties() {
    let (bus, mut server) = bus_with_duplex().await;
    let service = SystemService::new(Device::default());

    let set = properties(
        FIRMWARE_PATH,
        "Set",
        "ssv",
        &[
            Value::String(FIRMWARE_INTERFACE.to_owned()),
            Value::String("AutoUpdate".to_owned()),
            variant(SignatureType::Boolean, Value::Boolean(true)),
        ],
    );
    assert!(service.dispatch_alljoyn(&bus, &set).await.unwrap());
    let reply = read_message(&mut server).await.unwrap();
    assert_eq!(reply.message_type, MessageType::MethodReturn);
    assert!(*service
        .handler()
        .auto_update
        .lock()
        .expect("auto update mutex"));

    // L'interface Bluetooth n'existe pas sur `/net/allplay/Firmware`.
    let wrong_object = properties(
        FIRMWARE_PATH,
        "Get",
        "ss",
        &[
            Value::String(BLUETOOTH_CONTROL_INTERFACE.to_owned()),
            Value::String("Enabled".to_owned()),
        ],
    );
    assert!(service.dispatch_alljoyn(&bus, &wrong_object).await.unwrap());
    let reply = read_message(&mut server).await.unwrap();
    assert_eq!(error_name(&reply), Some(DBUS_ERROR_UNKNOWN_INTERFACE));
    bus.disconnect().await;
}

#[tokio::test]
async fn system_dispatch_rejects_malformed_messages() {
    let (bus, mut server) = bus_with_duplex().await;
    let service = SystemService::new(Device::default());

    // Un membre Properties inconnu est refusé explicitement.
    let request = properties(
        MCU_SYSTEM_PATH,
        "Invalidate",
        "s",
        &[Value::String(MCU_SYSTEM_INTERFACE.to_owned())],
    );
    assert!(service.dispatch_alljoyn(&bus, &request).await.unwrap());
    let reply = read_message(&mut server).await.unwrap();
    assert_eq!(error_name(&reply), Some(DBUS_ERROR_UNKNOWN_METHOD));
    bus.disconnect().await;
}

#[test]
fn object_descriptions_group_interfaces_per_object() {
    let media = MediaPlayerService::<Device>::alljoyn_object_descriptions();
    assert_eq!(media.len(), 1);
    assert_eq!(media[0].0, MEDIA_PLAYER_PATH);
    let mut advertised = media[0].1.to_vec();
    advertised.sort_unstable();
    let mut expected = MediaPlayerService::<Device>::interfaces().to_vec();
    expected.sort_unstable();
    assert_eq!(advertised, expected);

    let system = SystemService::<Device>::alljoyn_object_descriptions();
    assert_eq!(system.len(), 2);
    assert_eq!(system[0], (FIRMWARE_PATH, FIRMWARE_INTERFACES));
    assert_eq!(system[1], (MCU_SYSTEM_PATH, MCU_SYSTEM_INTERFACES));
    assert_eq!(
        SystemService::<Device>::interfaces_for(FIRMWARE_PATH),
        Some(FIRMWARE_INTERFACES)
    );
    assert_eq!(
        SystemService::<Device>::interfaces_for(MCU_SYSTEM_PATH),
        Some(MCU_SYSTEM_INTERFACES)
    );
    assert_eq!(
        SystemService::<Device>::interfaces_for("/net/allplay/Other"),
        None
    );
}

#[tokio::test]
async fn zero_argument_signal_is_emitted_without_arguments() {
    let (bus, mut server) = bus_with_duplex().await;
    let service = MediaPlayerService::new(Device::default());

    service
        .media_player()
        .emit_media_player_end_of_playback(&bus)
        .await
        .unwrap();

    let signal = read_message(&mut server).await.unwrap();
    assert_eq!(signal.message_type, MessageType::Signal);
    assert_eq!(
        signal.field(HEADER_FIELD_PATH),
        Some(&HeaderField::Path(MEDIA_PLAYER_PATH.to_owned()))
    );
    assert_eq!(
        signal.field(HEADER_FIELD_INTERFACE),
        Some(&HeaderField::Interface(MEDIA_PLAYER_INTERFACE.to_owned()))
    );
    assert_eq!(
        signal.field(HEADER_FIELD_MEMBER),
        Some(&HeaderField::Member("EndOfPlayback".to_owned()))
    );
    assert_eq!(
        signal.field(HEADER_FIELD_SIGNATURE),
        Some(&HeaderField::Signature(String::new()))
    );
    assert!(signal.decode_body().unwrap().is_empty());
    bus.disconnect().await;
}

#[tokio::test]
async fn property_change_emitter_is_namespaced_by_interface() {
    let (bus, mut server) = bus_with_duplex().await;
    let service = MediaPlayerService::new(Device::default());

    service
        .media_player()
        .org_alljoyn_control_volume_volume_changed(&bus, 42)
        .await
        .unwrap();

    let signal = read_message(&mut server).await.unwrap();
    assert_eq!(
        signal.field(HEADER_FIELD_INTERFACE),
        Some(&HeaderField::Interface(DBUS_PROPERTIES_SERVICE.to_owned()))
    );
    assert_eq!(
        signal.field(HEADER_FIELD_MEMBER),
        Some(&HeaderField::Member("PropertiesChanged".to_owned()))
    );
    assert_eq!(
        signal.field(HEADER_FIELD_SIGNATURE),
        Some(&HeaderField::Signature("sa{sv}as".to_owned()))
    );
    let body = signal.decode_body().unwrap();
    assert_eq!(body[0], Value::String(VOLUME_INTERFACE.to_owned()));
    bus.disconnect().await;
}

#[test]
fn service_exposes_alljoyn_constants() {
    assert_eq!(MediaPlayerService::<Device>::OBJECT_PATH, MEDIA_PLAYER_PATH);
    assert_eq!(MediaPlayerService::<Device>::SESSION_PORT, 1);
    assert_eq!(SystemService::<Device>::SESSION_PORT, 1000);
    assert_eq!(SystemService::<Device>::FIRMWARE_OBJECT_PATH, FIRMWARE_PATH);
    assert_eq!(
        SystemService::<Device>::MCU_SYSTEM_OBJECT_PATH,
        MCU_SYSTEM_PATH
    );
    let system = SystemService::new(Device::default());
    assert_eq!(
        system.firmware_introspection_xml(),
        system.introspection_xml(FIRMWARE_PATH).unwrap()
    );
    let _ = ServiceError::not_supported("test");
}
