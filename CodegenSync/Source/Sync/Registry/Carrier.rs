//! # CodegenSync::Sync::Registry::Carrier: generated Common IPC carrier rows and Mountain command rows
//!
//! ## Contract
//!
//! - `Schema index`: declares the carrier emitter children `Channel`,
//!   `SkyEvent`, `Priority`, `Route`, `Commands`, `Constants`, `Output`, `Text`
//!   and `Fn`, which splice Descriptor-derived rows into the twelve checked-in
//!   carrier destinations.
//! - `MUST` keep every authored shell byte and every generated row order
//!   unchanged (mechanism: each child splices only the rows between the
//!   recorded marker and end marker and stamps the producer banner once).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Carrier` declares the Rust carrier emitters.

pub mod Channel;

pub mod Commands;

pub mod Constants;

pub mod Fn;

pub mod Output;

pub mod Priority;

pub mod Route;

pub mod SkyEvent;

pub mod Text;
