//! # Template::CargoConfig::Source: the shared Cargo config head and tail sources
//!
//! ## Contract
//!
//! - `Head::Const`: the shared head source, before the per-Element hot-crate
//!   tables.
//! - `Tail::Const`: the shared tail source, from `[profile.release]` to the
//!   end.
//!
//! ## Limits
//!
//! - Does not parse or merge; `Compose` owns that.
//!
//! Schema index: `Source` declares its two constant leaves.

pub mod Head;

pub mod Tail;
