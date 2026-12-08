// SPDX-License-Identifier: BSL-1.0
//! Annonce `org.alljoyn.About` complète du lecteur factice.
//!
//! `rs-alljoyn` émet bien une annonce `About.Announce` à l'enregistrement d'un
//! service, mais sa métadonnée ne contient que `AppId` et `DefaultLanguage`.
//! Un lecteur AllPlay réel y ajoute notamment `DeviceId` : c'est cette valeur
//! que le meneur associe au nom `net.allplay.MediaPlayer.i<deviceId>` reçu
//! dans `CreateZone`. Sans elle, le meneur ne peut pas relier l'identifiant de
//! device au bus du lecteur, et ne contacte jamais l'esclave.
//!
//! Ce module réémet donc une annonce complète, avec les mêmes champs que le
//! device de référence. L'annonce est émise en signal *sessionless* : le
//! routeur peut la conserver et la rejouer aux abonnés `About` qui se
//! connectent plus tard, et une émission périodique couvre les cas où le lien
//! avec le meneur n'existe pas encore.

use allplay_server_base::alljoyn::names::{
    ABOUT_ANNOUNCE_MEMBER, ABOUT_ANNOUNCE_SIGNATURE, ALLJOYN_ABOUT_PATH, ALLJOYN_ABOUT_SERVICE,
};
use allplay_server_base::alljoyn::{BusAttachment, BusError, SignatureType, Value};

use crate::cli::Options;

/// Version du protocole `About` annoncée par le device de référence.
const ABOUT_VERSION: u16 = 1;

/// Nom d'application annoncé par l'endpoint média.
pub const MEDIA_APP_NAME: &str = "AllPlay Player";

/// Nom d'application annoncé par l'endpoint système.
pub const SYSTEM_APP_NAME: &str = "Qualcomm AllPlay Smart Audio Module";

/// Construit une valeur `a{sv}` à partir de paires nom / variante.
fn about_metadata(options: &Options, app_name: &str) -> Value {
    let string_type = SignatureType::String;
    let entry_type = SignatureType::DictEntry(
        Box::new(SignatureType::String),
        Box::new(SignatureType::Variant),
    );
    let text = |name: &str, value: &str| {
        Value::DictEntry(
            Box::new(Value::String(name.to_owned())),
            Box::new(Value::Variant {
                signature: SignatureType::String,
                value: Box::new(Value::String(value.to_owned())),
            }),
        )
    };
    let app_id = options.app_id;
    Value::Array {
        element_type: entry_type,
        values: vec![
            Value::DictEntry(
                Box::new(Value::String("AppId".to_owned())),
                Box::new(Value::Variant {
                    signature: SignatureType::Array(Box::new(SignatureType::Byte)),
                    value: Box::new(Value::Array {
                        element_type: SignatureType::Byte,
                        values: app_id.as_bytes().iter().copied().map(Value::Byte).collect(),
                    }),
                }),
            ),
            text("DefaultLanguage", "en"),
            text("DeviceName", &options.display_name),
            text("DeviceId", &options.device_id),
            text("AppName", app_name),
            text("Manufacturer", "Qualcomm Connected Experiences, Inc."),
            text("ModelNumber", "1"),
            text("Description", "AllPlay Player Runtime"),
            text("SoftwareVersion", "4.0.35"),
            text("AJSoftwareVersion", "v15.04.00"),
            Value::DictEntry(
                Box::new(Value::String("TimeSyncVersion".to_owned())),
                Box::new(Value::Variant {
                    signature: SignatureType::UInt16,
                    value: Box::new(Value::UInt16(2)),
                }),
            ),
            Value::DictEntry(
                Box::new(Value::String("SupportedLanguages".to_owned())),
                Box::new(Value::Variant {
                    signature: SignatureType::Array(Box::new(string_type.clone())),
                    value: Box::new(Value::Array {
                        element_type: string_type,
                        values: vec![Value::String("en".to_owned())],
                    }),
                }),
            ),
        ],
    }
}

/// Émet une annonce `About.Announce` complète pour un endpoint.
///
/// `port` est le port de session de l'endpoint : un lecteur physique en expose
/// deux (média sur `1`, système sur `1000`), chacun sur une connexion AllJoyn
/// distincte et donc avec un nom unique différent. `app_name` est le nom
/// d'application publié dans `AppName` ; il diffère entre les deux endpoints
/// sur un lecteur réel.
pub async fn announce(
    bus: &BusAttachment,
    options: &Options,
    objects: &[(&str, &[&str])],
    port: u16,
    app_name: &str,
) -> Result<(), BusError> {
    let string_type = SignatureType::String;
    let description_type = SignatureType::Struct(vec![
        SignatureType::ObjectPath,
        SignatureType::Array(Box::new(string_type.clone())),
    ]);
    let described = objects
        .iter()
        .map(|(path, interfaces)| {
            Value::Struct(vec![
                Value::ObjectPath((*path).to_owned()),
                Value::Array {
                    element_type: string_type.clone(),
                    values: interfaces
                        .iter()
                        .map(|interface| Value::String((*interface).to_owned()))
                        .collect(),
                },
            ])
        })
        .collect();

    bus.emit_sessionless_signal(
        ALLJOYN_ABOUT_PATH,
        ALLJOYN_ABOUT_SERVICE,
        ABOUT_ANNOUNCE_MEMBER,
        ABOUT_ANNOUNCE_SIGNATURE,
        &[
            Value::UInt16(ABOUT_VERSION),
            Value::UInt16(port),
            Value::Array {
                element_type: description_type,
                values: described,
            },
            about_metadata(options, app_name),
        ],
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options() -> Options {
        Options::parse(
            [
                "--name",
                "Salon de test",
                "--device-id",
                "00000000000000000000000000000001",
            ]
            .into_iter()
            .map(str::to_owned),
        )
        .unwrap()
        .unwrap()
    }

    fn metadata_string(name: &str, app_name: &str) -> Option<String> {
        let Value::Array { values, .. } = about_metadata(&options(), app_name) else {
            panic!("métadonnée attendue sous forme de dictionnaire");
        };
        values.iter().find_map(|entry| match entry {
            Value::DictEntry(key, value) if **key == Value::String(name.to_owned()) => {
                match value.as_ref() {
                    Value::Variant { value, .. } => match value.as_ref() {
                        Value::String(text) => Some(text.clone()),
                        _ => None,
                    },
                    _ => None,
                }
            }
            _ => None,
        })
    }

    #[test]
    fn metadata_exposes_the_device_id() {
        assert_eq!(
            metadata_string("DeviceId", MEDIA_APP_NAME).as_deref(),
            Some("00000000000000000000000000000001")
        );
    }

    #[test]
    fn media_endpoint_exposes_the_media_app_name() {
        assert_eq!(
            metadata_string("AppName", MEDIA_APP_NAME).as_deref(),
            Some("AllPlay Player")
        );
    }

    #[test]
    fn system_endpoint_exposes_the_mcu_system_app_name() {
        assert_eq!(
            metadata_string("AppName", SYSTEM_APP_NAME).as_deref(),
            Some("Qualcomm AllPlay Smart Audio Module")
        );
    }
}
