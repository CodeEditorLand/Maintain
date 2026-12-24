//! # Run::Values::Fallback::Path::LogFile: the run log file
//!
//! ## Contract
//!
//! - `Const`: `"Target/run.log"`, the path a run writes its log to when it
//!   writes one.
//!
//! ## Limits
//!
//! - Does not create the file or its directory.

/// The file a run logs to.
pub const Const:&str = "Target/run.log";
