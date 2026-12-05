//! # Build::Edit: the three configuration editors
//!
//! ## What this is
//!
//! One writer per configuration file: the Tauri JSON/JSON5 document, the
//! `Cargo.toml` manifest, and the Apple `Info.plist` template.
//!
//! ## Why it exists
//!
//! A build renames the product, so three files must agree on the new name,
//! identifier and version. One editor per format means a format has one
//! spelling of each key and one place that decides whether a write happens.
//!
//! ## What it refuses
//!
//! - A second writer: no other module opens these files.
//! - A blind write: an editor returns `false` when nothing changed.
//! - A renamed key: the document keys are the shipped contract.
//!
//! Schema index: `Edit` declares the three configuration editors.

pub mod JSON;

pub mod Plist;

pub mod TOML;
