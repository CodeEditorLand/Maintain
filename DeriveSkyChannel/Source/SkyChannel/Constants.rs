//! # DeriveSkyChannel::SkyChannel::Constants: the source trees the Sky channel scan reads
//!
//! ## Contract
//!
//! - `Schema index`: declares `Mountain`, `Vine` and `Sky`; owns no definition.

#[path = "Constants/Mountain.rs"]
pub mod Mountain;

#[path = "Constants/Vine.rs"]
pub mod Vine;

#[path = "Constants/Sky.rs"]
pub mod Sky;
