// SPDX-License-Identifier: BSL-1.0
//! Traces horodatées des messages AllJoyn observés par le serveur factice.
//!
//! Les messages entrants sont lus depuis
//! [`BusAttachment::subscribe`](allplay_server_base::alljoyn::BusAttachment::subscribe),
//! qui délivre aussi les messages de contrôle de session (`AcceptSession`).
//! `alljoyn` n'expose pas de point d'observation des messages sortants : les
//! appels et signaux émis par le serveur sont donc tracés explicitement à leur
//! point d'émission.
//!
//! Une ligne de trace se lit de gauche à droite :
//!
//! ```text
//! [    1.234s] << appel   :abcd.2 -> :demo.1  ses=4  /net/allplay/MediaPlayer  net.allplay.ZoneManager.SetZoneLead  sig="squ"  corps=["zone", "192.0.2.10", 5000]
//! ```
//!
//! `<<` désigne un message entrant, `>>` un appel ou un signal sortant émis
//! explicitement et `--` une information locale.

use std::time::Instant;

use allplay_server_base::alljoyn::{
    HeaderField, Message, MessageType, Value, HEADER_FIELD_DESTINATION, HEADER_FIELD_ERROR_NAME,
    HEADER_FIELD_INTERFACE, HEADER_FIELD_MEMBER, HEADER_FIELD_PATH, HEADER_FIELD_REPLY_SERIAL,
    HEADER_FIELD_SENDER, HEADER_FIELD_SESSION_ID, HEADER_FIELD_SIGNATURE,
};

/// Longueur maximale du corps affiché sur une ligne de trace.
const MAX_BODY_LEN: usize = 1600;

/// Traceur partagé par le serveur et ses handlers.
#[derive(Clone)]
pub struct Tracer {
    start: Instant,
}

impl Tracer {
    /// Crée un traceur dont l'origine temporelle est l'instant présent.
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }

    /// Trace un message reçu du bus.
    pub fn incoming(&self, message: &Message) {
        let kind = match message.message_type {
            MessageType::MethodCall => "appel",
            MessageType::MethodReturn => "retour",
            MessageType::Error => "erreur",
            MessageType::Signal => "signal",
        };
        let sender = field_str(message, HEADER_FIELD_SENDER).unwrap_or("-");
        let destination = field_str(message, HEADER_FIELD_DESTINATION).unwrap_or("*");
        let path = field_str(message, HEADER_FIELD_PATH).unwrap_or("-");
        let interface = field_str(message, HEADER_FIELD_INTERFACE).unwrap_or("");
        let member = field_str(message, HEADER_FIELD_MEMBER)
            .or_else(|| field_str(message, HEADER_FIELD_ERROR_NAME))
            .unwrap_or("");
        let signature = field_str(message, HEADER_FIELD_SIGNATURE).unwrap_or("");

        let mut details = String::new();
        if let Some(session) = field_u32(message, HEADER_FIELD_SESSION_ID) {
            details.push_str(&format!(" ses={session}"));
        }
        if let Some(reply) = field_u32(message, HEADER_FIELD_REPLY_SERIAL) {
            details.push_str(&format!(" rép={reply}"));
        }

        let what = if interface.is_empty() {
            member.to_owned()
        } else if member.is_empty() {
            interface.to_owned()
        } else {
            format!("{interface}.{member}")
        };
        let body = format_body(message);

        println!(
            "[{:>9.3}s] << {kind:<6} {sender} -> {destination}{details}  {path}  {what}  sig=\"{signature}\"  corps={body}",
            self.elapsed()
        );
    }

    /// Trace un appel sortant émis explicitement par le serveur.
    pub fn outgoing_call(
        &self,
        destination: &str,
        interface: &str,
        member: &str,
        signature: &str,
        body: &str,
    ) {
        println!(
            "[{:>9.3}s] >> appel  nous -> {destination}  {interface}.{member}  sig=\"{signature}\"  corps={body}",
            self.elapsed()
        );
    }

    /// Trace un signal sortant émis explicitement par le serveur.
    pub fn outgoing_signal(
        &self,
        destination: &str,
        interface: &str,
        member: &str,
        signature: &str,
        body: &str,
    ) {
        println!(
            "[{:>9.3}s] >> signal nous -> {destination}  {interface}.{member}  sig=\"{signature}\"  corps={body}",
            self.elapsed()
        );
    }

    /// Trace l'entrée dans un handler applicatif.
    pub fn handler(&self, member: &str, detail: &str) {
        println!("[{:>9.3}s] -- handler {member} : {detail}", self.elapsed());
    }

    /// Trace une information locale.
    pub fn info(&self, message: &str) {
        println!("[{:>9.3}s] -- {message}", self.elapsed());
    }

    /// Signale que des messages ont été perdus par le canal de diffusion.
    pub fn lagged(&self, count: u64) {
        println!(
            "[{:>9.3}s] !! {count} message(s) non tracé(s) : le canal entrant a débordé",
            self.elapsed()
        );
    }

    fn elapsed(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }
}

impl Default for Tracer {
    fn default() -> Self {
        Self::new()
    }
}

fn field_str(message: &Message, code: u8) -> Option<&str> {
    match message.field(code) {
        Some(HeaderField::Path(value))
        | Some(HeaderField::Interface(value))
        | Some(HeaderField::Member(value))
        | Some(HeaderField::ErrorName(value))
        | Some(HeaderField::Destination(value))
        | Some(HeaderField::Sender(value))
        | Some(HeaderField::Signature(value)) => Some(value),
        _ => None,
    }
}

fn field_u32(message: &Message, code: u8) -> Option<u32> {
    match message.field(code) {
        Some(HeaderField::ReplySerial(value))
        | Some(HeaderField::UnixFds(value))
        | Some(HeaderField::SessionId(value)) => Some(*value),
        _ => None,
    }
}

/// Décode le corps du message et le formate de façon compacte.
fn format_body(message: &Message) -> String {
    match message.decode_body() {
        Ok(values) => {
            let rendered = values
                .iter()
                .map(format_value)
                .collect::<Vec<_>>()
                .join(", ");
            truncate(rendered)
        }
        Err(error) => format!("<corps indécodable : {error}>"),
    }
}

/// Formate une valeur AllJoyn de façon lisible.
fn format_value(value: &Value) -> String {
    match value {
        Value::Byte(value) => value.to_string(),
        Value::Boolean(value) => value.to_string(),
        Value::Int16(value) => value.to_string(),
        Value::UInt16(value) => value.to_string(),
        Value::Int32(value) => value.to_string(),
        Value::UInt32(value) => value.to_string(),
        Value::Int64(value) => value.to_string(),
        Value::UInt64(value) => value.to_string(),
        Value::Double(value) => value.to_string(),
        Value::String(value) => format!("{value:?}"),
        Value::ObjectPath(value) => format!("\"{value}\""),
        Value::Signature(value) => format!("sig({value})"),
        Value::Handle(value) => format!("fd({value})"),
        Value::Struct(values) => {
            let fields = values.iter().map(format_value).collect::<Vec<_>>();
            format!("({})", fields.join(", "))
        }
        Value::DictEntry(key, value) => {
            format!("{}: {}", format_value(key), format_value(value))
        }
        Value::Variant { value, .. } => format!("v({})", format_value(value)),
        Value::Array { values, .. } => {
            if values
                .iter()
                .all(|value| matches!(value, Value::DictEntry(_, _)))
            {
                let entries = values.iter().map(format_value).collect::<Vec<_>>();
                format!("{{{}}}", entries.join(", "))
            } else {
                let items = values.iter().map(format_value).collect::<Vec<_>>();
                format!("[{}]", items.join(", "))
            }
        }
    }
}

fn truncate(rendered: String) -> String {
    if rendered.chars().count() <= MAX_BODY_LEN {
        return rendered;
    }
    let mut shortened = rendered.chars().take(MAX_BODY_LEN).collect::<String>();
    shortened.push('…');
    shortened
}

#[cfg(test)]
mod tests {
    use super::*;
    use allplay_server_base::alljoyn::SignatureType;

    #[test]
    fn arrays_of_dictionary_entries_use_map_syntax() {
        let value = Value::Array {
            element_type: SignatureType::DictEntry(
                Box::new(SignatureType::String),
                Box::new(SignatureType::Int32),
            ),
            values: vec![
                Value::DictEntry(
                    Box::new(Value::String("a".to_owned())),
                    Box::new(Value::Int32(1)),
                ),
                Value::DictEntry(
                    Box::new(Value::String("b".to_owned())),
                    Box::new(Value::Int32(2)),
                ),
            ],
        };
        assert_eq!(format_value(&value), "{\"a\": 1, \"b\": 2}");
    }

    #[test]
    fn variants_and_plain_arrays_are_readable() {
        let variant = Value::Variant {
            signature: SignatureType::String,
            value: Box::new(Value::String("meneur".to_owned())),
        };
        assert_eq!(format_value(&variant), "v(\"meneur\")");

        let array = Value::Array {
            element_type: SignatureType::String,
            values: vec![Value::String("a".to_owned()), Value::String("b".to_owned())],
        };
        assert_eq!(format_value(&array), "[\"a\", \"b\"]");
    }

    #[test]
    fn truncation_keeps_the_limit_and_marks_the_end() {
        let shortened = truncate("x".repeat(MAX_BODY_LEN + 10));
        assert_eq!(shortened.chars().count(), MAX_BODY_LEN + 1);
        assert!(shortened.ends_with('…'));
    }
}
