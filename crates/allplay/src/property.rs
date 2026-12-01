// SPDX-License-Identifier: BSL-1.0
//! Accès aux propriétés AllJoyn via `org.freedesktop.DBus.Properties`.

use alljoyn::{AllJoynValue, AllJoynVariant, BusAttachment, BusError, Value};

const PROPERTIES_INTERFACE: &str = "org.freedesktop.DBus.Properties";

struct PropertyProxy<'a> {
    bus: &'a BusAttachment,
    destination: &'a str,
    path: &'a str,
    session_id: Option<u32>,
}

impl PropertyProxy<'_> {
    async fn call(
        &self,
        member: &str,
        signature: &str,
        arguments: &[Value],
    ) -> Result<Vec<Value>, BusError> {
        let proxy = self.bus.proxy_object(self.destination, self.path);
        let proxy = match self.session_id {
            Some(session_id) => proxy.with_session_id(session_id),
            None => proxy,
        };
        proxy
            .call_method(PROPERTIES_INTERFACE, member, signature, arguments)
            .await
    }
}

/// Lit une propriété et la convertit vers `T`.
pub(crate) async fn get<T: AllJoynValue>(
    bus: &BusAttachment,
    destination: &str,
    path: &str,
    session_id: Option<u32>,
    interface: &str,
    property: &str,
) -> Result<T, BusError> {
    let proxy = PropertyProxy {
        bus,
        destination,
        path,
        session_id,
    };
    let values = proxy
        .call(
            "Get",
            "ss",
            &[
                Value::String(interface.to_owned()),
                Value::String(property.to_owned()),
            ],
        )
        .await?;
    let [Value::Variant { value, .. }] = values.as_slice() else {
        return Err(BusError::InvalidServiceValue(
            "expected a variant property value".to_owned(),
        ));
    };
    T::from_value((**value).clone()).map_err(BusError::InvalidServiceValue)
}

/// Écrit une propriété.
pub(crate) async fn set<T: AllJoynValue>(
    bus: &BusAttachment,
    destination: &str,
    path: &str,
    session_id: Option<u32>,
    interface: &str,
    property: &str,
    value: T,
) -> Result<(), BusError> {
    let variant = AllJoynVariant::new(value).map_err(BusError::InvalidServiceValue)?;
    let value = variant
        .into_value()
        .map_err(BusError::InvalidServiceValue)?;
    let proxy = PropertyProxy {
        bus,
        destination,
        path,
        session_id,
    };
    let values = proxy
        .call(
            "Set",
            "ssv",
            &[
                Value::String(interface.to_owned()),
                Value::String(property.to_owned()),
                value,
            ],
        )
        .await?;
    if values.is_empty() {
        Ok(())
    } else {
        Err(BusError::InvalidServiceValue(
            "Properties.Set returned unexpected values".to_owned(),
        ))
    }
}
