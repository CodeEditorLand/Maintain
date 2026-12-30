//! # SkyEvent: the DefineSkyEvents macro table with Rust and TypeScript spellings
//!
//! ## Contract
//!
//! - `Raw::Fn(LandRoot)`: the event rows with the Rust variant spelling.
//! - `Spelled::Fn(LandRoot)`: the event rows with the TypeScript property
//!   spelling resolved through the Common `const Aliases` table.
//! - `MUST` derive every row from `DeriveChannel::Channel::Extract::Fn::Fn` and the
//!   alias pairs from `DeriveChannel::Channel::Extract::Aliases::Fn`; never from a
//!   regex over the file text or a local copy.
//!
//! ## Limits
//!
//! - Does not render or write the TypeScript mirror;
//!   CodegenSync::Sync::Registry::SkyEvent owns the renderer.

pub mod CommonAliases;

pub mod Constants;

pub mod Raw;

pub mod Rows;

pub mod Spelled;
