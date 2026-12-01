// SPDX-License-Identifier: BSL-1.0
//! Appels AllJoyn sans réponse.

use alljoyn::{
    encode_body, BusAttachment, BusError, Endian, HeaderField, Message, MessageType, Value,
};

/// Bit `NO_REPLY` des en-têtes D-Bus/AllJoyn.
const NO_REPLY_FLAG: u8 = 0x01;

/// Envoie un appel de méthode sans attendre de réponse.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn call_no_reply(
    bus: &BusAttachment,
    destination: &str,
    path: &str,
    session_id: Option<u32>,
    interface: &str,
    member: &str,
    signature: &str,
    arguments: &[Value],
) -> Result<(), BusError> {
    let body = encode_body(Endian::Little, signature, arguments)?;
    let mut fields = vec![
        HeaderField::Path(path.to_owned()),
        HeaderField::Interface(interface.to_owned()),
        HeaderField::Member(member.to_owned()),
        HeaderField::Destination(destination.to_owned()),
        HeaderField::Signature(signature.to_owned()),
    ];
    if let Some(session_id) = session_id {
        fields.push(HeaderField::SessionId(session_id));
    }
    bus.send(Message {
        endian: Endian::Little,
        message_type: MessageType::MethodCall,
        flags: NO_REPLY_FLAG,
        version: 1,
        serial: 0,
        fields,
        body,
    })
    .await?;
    Ok(())
}
