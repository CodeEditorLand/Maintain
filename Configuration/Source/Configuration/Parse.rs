//! # Configuration::Parse: the two clap value parsers
//!
//! ## Contract
//!
//! - `Schema index`: declares `KeyValue` (one `KEY=VALUE` pair) and `Profile`
//!   (one validated profile name).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one parser.
//! - Does not expose a public surface: both parsers are `pub(crate)`.
//!
//! Schema index: `Parse` declares the shared value parsers.

pub mod KeyValue;

pub mod Profile;
