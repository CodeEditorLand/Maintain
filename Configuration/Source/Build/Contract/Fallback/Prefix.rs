//! # Build::Contract::Fallback::Prefix: the bundle identifier prefix
//!
//! ## Contract
//!
//! - `Const: &str = "land.editor.binary"`: the reverse-domain prefix a build
//!   falls back to when `--Prefix` and `MOUNTAIN_BUNDLE_ID_PREFIX` are both
//!   absent.
//! - `MUST` the value keep its shipped literal spelling.
//!
//! ## Limits
//!
//! - Only the prefix literal; does not validate or compose the bundle
//!   identifier.

/// The bundle identifier prefix a build falls back to.
pub const Const:&str = "land.editor.binary";
