//! # Repository::Read::Walk::Depth: how deep a repository sits
//!
//! ## Contract
//!
//! - `Fn(At: &Path) -> usize`: count the path components of `At`.
//! - `MUST` count components of the path as given, with no filesystem access.
//!
//! ## Limits
//!
//! - Does not canonicalise, resolve symlinks, or check that `At` exists.
//!
//! Because: `Pin`, `Advance` and `Run` all order repositories bottom-up by the
//! same measure.

/// Count how deep `At` sits, measured in path components.
pub fn Fn(At: &Path) -> usize { At.components().count() }

use std::path::Path;
