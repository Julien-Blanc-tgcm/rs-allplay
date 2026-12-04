// SPDX-License-Identifier: BSL-1.0
//! Vérifie le câblage des clients avec les objets des XML d'introspection.

use allplay_client_base::alljoyn::BusAttachment;
use allplay_client_base::constants::{
    FIRMWARE_PATH, MCU_SYSTEM_PATH, MEDIA_PLAYER_PATH, MEDIA_PLAYER_SERVICE,
};
use allplay_client_base::{
    BluetoothControlClient, FirmwareClient, McuClient, McuSystemClient, MediaPlayerClient,
    VolumeClient, ZoneManagerClient,
};

#[test]
fn media_clients_target_the_media_player_object() {
    let bus = BusAttachment::new();

    let player = MediaPlayerClient::new(&bus);
    assert_eq!(player.path(), MEDIA_PLAYER_PATH);
    assert_eq!(player.destination(), MEDIA_PLAYER_SERVICE);

    let zones = ZoneManagerClient::new(&bus);
    assert_eq!(zones.path(), MEDIA_PLAYER_PATH);
    assert_eq!(zones.destination(), MEDIA_PLAYER_SERVICE);

    let mcu = McuClient::new(&bus);
    assert_eq!(mcu.path(), MEDIA_PLAYER_PATH);
    assert_eq!(mcu.destination(), MEDIA_PLAYER_SERVICE);

    let volume = VolumeClient::new(&bus);
    assert_eq!(volume.path(), MEDIA_PLAYER_PATH);
    assert_eq!(volume.destination(), MEDIA_PLAYER_SERVICE);
}

#[test]
fn mcu_endpoint_clients_target_their_objects() {
    let bus = BusAttachment::new();

    let firmware = FirmwareClient::new(&bus);
    assert_eq!(firmware.path(), FIRMWARE_PATH);

    let system = McuSystemClient::new(&bus);
    assert_eq!(system.path(), MCU_SYSTEM_PATH);

    let bluetooth = BluetoothControlClient::new(&bus);
    assert_eq!(bluetooth.path(), MCU_SYSTEM_PATH);
}

#[test]
fn for_service_sets_the_discovered_unique_name() {
    let bus = BusAttachment::new();
    let player = MediaPlayerClient::for_service(&bus, ":example.device").with_session_id(7);

    assert_eq!(player.destination(), ":example.device");
    assert_eq!(player.path(), MEDIA_PLAYER_PATH);
    assert_eq!(player.session_id(), Some(7));
}
