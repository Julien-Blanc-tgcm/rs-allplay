// SPDX-License-Identifier: BSL-1.0
//! Erreur applicative remontée par les handlers AllPlay.

use std::fmt;

/// Erreur renvoyée par un handler d'interface.
///
/// Les macros de service AllJoyn transforment toute erreur implémentant
/// [`fmt::Display`] en réponse `org.alljoyn.Error.Failed`. `ServiceError`
/// fournit donc un message lisible et permet à l'application de convertir ses
/// propres erreurs avec [`From`] :
///
/// ```
/// use allplay_server_base::ServiceError;
///
/// struct PlayerError;
///
/// impl From<PlayerError> for ServiceError {
///     fn from(_: PlayerError) -> Self {
///         ServiceError::new("le lecteur a échoué")
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceError {
    message: String,
}

impl ServiceError {
    /// Construit une erreur à partir d'un message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// Signale qu'un membre n'est pas implémenté par le handler.
    ///
    /// C'est la valeur par défaut de toutes les méthodes des traits de handler,
    /// ce qui permet de n'implémenter que les fonctions réellement prises en
    /// charge par un device.
    pub fn not_supported(member: &str) -> Self {
        Self::new(format!(
            "{member} n'est pas implémenté par ce serveur AllPlay"
        ))
    }

    /// Message associé à l'erreur.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ServiceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ServiceError {}

impl From<String> for ServiceError {
    fn from(message: String) -> Self {
        Self::new(message)
    }
}

impl From<&str> for ServiceError {
    fn from(message: &str) -> Self {
        Self::new(message)
    }
}

/// Résultat renvoyé par les méthodes des traits de handler.
pub type HandlerResult<T> = Result<T, ServiceError>;
