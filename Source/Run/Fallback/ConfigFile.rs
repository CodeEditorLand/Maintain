
//! # Run::Fallback::ConfigFile: the configuration file a run reads
//!
//! ## What this is
//!
//! The path of the configuration a run reads when `--Config` is absent.
//!
//! ## What it refuses
//!
//! - A derived spelling: the value is the shipped literal.

/// The configuration file a run reads.
pub const Const:&str = ".vscode/land-config.json";
