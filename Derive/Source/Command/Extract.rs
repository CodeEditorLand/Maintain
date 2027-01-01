//! # Derive::Command::Extract: registrations read structurally
//!
//! ## Contract
//!
//! - `Fn(Text, Path) -> Result<Extraction::ProjectExtraction, Vec<String>>`:
//!   parses one TypeScript module and records top-level
//!   `CommandsRegistry.registerCommand`,
//!   `CommandsRegistry.registerCommandAlias` and `MenuRegistry.appendMenuItem`
//!   calls.
//! - `MUST` read `command.id` by property name, never by argument position
//!   (mechanism: `Property` lookup).
//! - `MUST` preserve source order in `Registration` and `Contribution`
//!   (mechanism: `Vec` push order).
//! - Refuses a registrar call whose identity is not a string literal or whose
//!   entry is not an object literal: recorded in `Extraction::Unresolved`
//!   (mechanism: `match`).
//! - Refuses a call nested inside a handler: only statement-level calls are
//!   read (mechanism: `match` over top-level `Program.body`).
//!
//! ## Limits
//!
//! - Does not read calls inside function bodies or nested blocks.
//! - Does not resolve an identifier, member expression or template identity.
//! - Does not classify registrar functions outside the three names above.
//!
//! Implementation detail: `Extractor`, `Ident`, `Text`, `Value` and
//! `Property` are used by `Fn` alone.

#[path = "Extract/Extractor.rs"]
pub mod Extractor;

#[path = "Extract/Fn.rs"]
pub mod Fn;

#[path = "Extract/Ident.rs"]
pub mod Ident;

#[path = "Extract/Property.rs"]
pub mod Property;

#[path = "Extract/Text.rs"]
pub mod Text;

#[path = "Extract/Value.rs"]
pub mod Value;
