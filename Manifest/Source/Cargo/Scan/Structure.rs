//! # Manifest::Cargo::Scan::Structure: Structure category router
//!
//! ## Contract
//!
//! - Declares the `Structure` children of `Manifest::Cargo::Scan`: `Sections`,
//!   `Header`, `Dependency`, `Braces`, `Split`, `Key`; each is read from
//!   `Scan/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Sections.rs"]
pub(in crate::Cargo) mod Sections;

#[path = "Header.rs"]
pub(in crate::Cargo) mod Header;

#[path = "Dependency.rs"]
pub(in crate::Cargo) mod Dependency;

#[path = "Braces.rs"]
pub(in crate::Cargo) mod Braces;

#[path = "Split.rs"]
pub(in crate::Cargo) mod Split;

#[path = "Key.rs"]
pub(in crate::Cargo) mod Key;
