//! # DeriveSkyChannel::SkyChannel::Extract::Helper: the `...::<Module>::Fn` helper references and their resolution.
//!
//! ## Contract
//!
//! - `Helper`: one `...::<Module>::Fn` path reference that may name an emitting
//!   helper.
//! - `Helpers`: read every `...::<Module>::Fn` path reference in one Rust
//!   module.
//! - `Resolve`: add one emit row per helper reference whose module path suffix
//!   matches an emitting file's module path.
//! - `Module_Key`: the module path a repository-relative source file names.
//! - `Common_Suffix`: the number of trailing path segments two module paths
//!   share.
//!
//! ## Limits
//!
//! - Resolves a `::Fn` reference only against the scanned files' module paths;
//!   a reference with fewer than two module segments or to a module outside the
//!   scanned tree is invisible.
//!
//! Because: a live caller reaches an emitting module through a helper
//! reference, so the provenance join is one module-path suffix match.

#[path = "Helper/Common_Suffix.rs"]
pub mod Common_Suffix;

#[path = "Helper/Helper.rs"]
pub mod Helper;

#[path = "Helper/Helpers.rs"]
pub mod Helpers;

#[path = "Helper/Module_Key.rs"]
pub mod Module_Key;

#[path = "Helper/Resolve.rs"]
pub mod Resolve;
