//! # Template::CargoConfig::View: the Topcoat views and composed texts
//!
//! ## Contract
//!
//! - `Template::Fn(Text) -> impl View + use<>`: render the composed Cargo
//!   config through Topcoat.
//! - `Text::Fn() -> Result<String, String>`: compose the shared head and shared
//!   tail into one TOML text. The workspace root is the only config target; no
//!   Element carries a profile table.
//!
//! ## Limits
//!
//! - Does not write files; `Project::Write::Fn` owns projection.
//!
//! Schema index: `View` declares its two leaves.

pub mod Template;

pub mod Text;
