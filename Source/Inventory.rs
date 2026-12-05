//! # Inventory: every manifest the policy lets a pass see, as a table
//!
//! ## What this is
//!
//! The inventory: one row per manifest, carrying the ecosystem that owns it,
//! where it sits, and the name and version it declares.
//!
//! ## Why it exists
//!
//! Discovery already answers where the manifests are, and each manifest
//! answers what it calls itself. The inventory is those two answers joined
//! into one table, so a maintainer reads the whole tree's names and versions
//! without opening a file, and a count can never disagree with the rows.
//!
//! ## What it refuses
//!
//! - A second walk: the manifests come from the policy's scope, so the
//!   inventory sees exactly what the update pass sees.
//! - A second scanner: the entries of a manifest belong to the manifest
//!   context; this family reads only the two keys a package declares about
//!   itself.
//! - A write: the inventory reads and prints.
//!
//! Schema index: this file declares its children and holds no definition.

pub mod Fork;

pub mod Manifests;

pub mod Row;
