//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Suffix: the suffix literals that narrow a dynamic `format!` channel prefix.
//!
//! ## Contract
//!
//! - `Collect_Suffixes`: the suffix literals named in one module, narrowed to
//!   strings that complete at least one `Events` wire.
//! - `Suffix_Candidates`: the suffix candidates one string literal can name.
//! - `Add_Suffix_Token`: add the suffix one token names and its kebab-case
//!   spelling.
//! - `Kebab`: the kebab-case spelling of a camelCase suffix (`setHtml` ->
//!   `set-html`).
//!
//! ## Limits
//!
//! - Reads string literals in the same module only; a suffix supplied only by a
//!   caller or built at run time is not recovered.
//!
//! Because: a dynamic `format!` prefix expands only to the wires the module
//! itself names as suffixes.

#[path = "Suffix/Add_Suffix_Token.rs"]
pub mod Add_Suffix_Token;

#[path = "Suffix/Collect_Suffixes.rs"]
pub mod Collect_Suffixes;

#[path = "Suffix/Kebab.rs"]
pub mod Kebab;

#[path = "Suffix/Suffix_Candidates.rs"]
pub mod Suffix_Candidates;
