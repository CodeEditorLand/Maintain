//! # Run::Profile: the run profiles
//!
//! ## What this is
//!
//! A run profile as the configuration declares it, its run settings, and the
//! queries over a profile: load, alias, default, validate, merge, build from
//! the environment, and read its settings.
//!
//! ## Why it exists
//!
//! A profile is the unit a maintainer names, so it must carry everything a
//! run needs and nothing a run derives. Keeping the shape and the queries in
//! one family means the file's spelling and the code that reads it cannot
//! drift.
//!
//! ## What it refuses
//!
//! - A derived key: every field pins the shipped spelling.
//! - A second alias table: aliases are a parameter, not a global.
//! - A silent merge: the second profile overrides the first, field by field.
//!
//! Schema index: `Profile` declares the run-profile surface.

pub mod Alias;

pub mod Config;

pub mod Default;

pub mod Entry;

pub mod Environment;

pub mod Load;

pub mod Merge;

pub mod Settings;

pub mod Validate;
