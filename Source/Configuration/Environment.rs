//! # Configuration::Environment: the inventory of environment variables
//!
//! ## What this is
//!
//! The environment variables the build knows, grouped by the layer that
//! reads them: build flags, build configuration, Node, Rust, Mountain,
//! Tauri, Apple signing, Android, CI, API and everything else.
//!
//! ## Why it exists
//!
//! A variable a build reads but the file does not describe is a variable
//! nobody can audit. Grouping the declarations by layer means a maintainer
//! reads the same shape the build does.
//!
//! ## What it refuses
//!
//! - A flat list: the layer is part of the address.
//! - A second declaration site: one block per variable.
//! - A secret: `sensitive` marks a variable, it never holds one.
//!
//! Schema index: `Environment` declares the variable inventory.

pub mod Info;

pub mod Inventory;
