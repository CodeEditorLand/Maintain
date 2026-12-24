//! # Template::CargoConfig::View: the Topcoat views and composed texts
//!
//! ## Contract
//!
//! - `Template::Fn(Text) -> impl View + use<>`: render the composed Cargo
//!   config through Topcoat.
//! - `Text::Fn(Hot) -> Result<String, String>`: compose the shared head, `Hot`
//!   tables and shared tail into one TOML text.
//! - `Element::Fn(Hot) -> Result<String, String>`: compose an Element config:
//!   only its `[profile.dev.package.<hot>]` tables.
//!
//! ## Limits
//!
//! - Does not write files; `Project::Write::Fn` owns projection.
//!
//! Schema index: `View` declares its three leaves.

pub mod Element;

pub mod Template;

pub mod Text;
