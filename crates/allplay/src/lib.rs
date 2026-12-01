// SPDX-License-Identifier: BSL-1.0
//! Implémentation d'AllPlay au-dessus d'[`alljoyn`].
//!
//! AllPlay est un protocole audio multi-zones (multi-room) développé par
//! Qualcomm. Il n'est pas décrit publiquement et le framework AllPlay de
//! Qualcomm n'est pas distribué en code source. Comme AllPlay repose sur
//! AllJoyn pour la découverte, les sessions et les appels de méthodes, son
//! fonctionnement peut être reconstitué à partir du trafic et d'implémentations
//! tierces, par exemple
//! [`AllPlayMediaPlayer`](https://github.com/dotMorten/AllPlayMediaPlayer).
//!
//! Ce crate fournit les briques propres à AllPlay et s'appuie sur `alljoyn`
//! pour le transport et les primitives de bus.
//!
//! # Exemple
//!
//! ```
//! use allplay::alljoyn::BusAttachment;
//!
//! let bus = BusAttachment::new();
//! assert_eq!(bus.unique_name(), None);
//! ```
//!
//! Le crate réexporte [`alljoyn`] pour que les utilisateurs d'AllPlay n'aient
//! pas à déclarer eux-mêmes les deux dépendances.

pub use alljoyn;
