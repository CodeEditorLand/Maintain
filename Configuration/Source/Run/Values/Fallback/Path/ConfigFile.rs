//! # Run::Values::Fallback::Path::ConfigFile: the configuration file a run reads
//!
//! ## Contract
//!
//! - `Const`: `".vscode/land-config.json"`, the configuration file a run reads
//!   when `--Config` is absent.
//!
//! ## Limits
//!
//! - Does not read or parse the file; callers open the literal path.

/// The configuration file a run reads.
pub const Const:&str = ".vscode/land-config.json";
