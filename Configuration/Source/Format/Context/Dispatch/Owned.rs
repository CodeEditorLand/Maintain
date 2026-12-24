//! # Format::Context::Dispatch::Owned: Every extension a formatter owns, and the pass that owns it.
//!
//! ## Contract
//!
//! - `Const`: Every extension a formatter owns, and the pass that owns it.
//!
//! ## Limits
//!
//! - One leaf of `Format::Context::Dispatch`; the parent module owns the shared contract.

use crate::Format::Kind;

/// Every extension a formatter owns, and the pass that owns it.
///
/// The Prettier rows are the set its configuration and ignore file already
/// cover: the markup and template extensions, the styles, the JSON family,
/// TOML, YAML and the two Markdown extensions. A Markdown file also
/// receives the native table pass, which `Tree` adds beside this one so the
/// tables are normalised before Prettier reads the prose.
pub const Const:[(&str, Kind::Enum); 27] = [
