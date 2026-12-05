
//! # Build::Fallback::Prefix: the bundle identifier prefix
//!
//! ## What this is
//!
//! The reverse-domain prefix a build falls back to when `--Prefix` and
//! `MOUNTAIN_BUNDLE_ID_PREFIX` are both absent.
//!
//! ## Why it exists
//!
//! The generated bundle identifier is the prefix plus the flavour words, so
//! the fallback decides which identifier a signed artefact carries.
//!
//! ## What it refuses
//!
//! - A derived spelling: the value is the shipped literal.

/// The bundle identifier prefix a build falls back to.
pub const Const:&str = "land.editor.binary";
