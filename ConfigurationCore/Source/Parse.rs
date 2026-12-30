//! # ConfigurationCore::Parse: the two clap value parsers
//!
//! ## Contract
//!
//! - `Schema index`: declares `KeyValue` (one `KEY=VALUE` pair) and `Profile`
//!   (one validated profile name).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one parser.
//! - Exposes both parsers as `pub` for the Maintain consumers through
//!   `::ConfigurationCore::Parse`.
//!
//! Schema index: `Parse` declares the shared value parsers.

pub mod KeyValue;

pub mod Profile;
