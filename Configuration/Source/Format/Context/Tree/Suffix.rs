//! # Format::Context::Tree::Suffix: The directory suffixes the walk never enters.
//!
//! ## Contract
//!
//! - `Const`: The directory suffixes the walk never enters.
//!
//! ## Limits
//!
//! - One leaf of `Format::Context::Tree`; the parent module owns the shared
//!   contract.

/// The directory suffixes the walk never enters.
///
/// A bare name is too generic for these: `doc`, `debug` and `release` are
/// ordinary words, and only the rustdoc tree and the Tauri codegen cache
/// are generated output. `tauri-codegen-assets` is a whole directory name,
/// so it is listed as a one-segment suffix.
pub const Const:[&[&str]; 4] = [
	&["Documentation", "Rust", "doc"],

	&["Documentation", "Rust", "debug"],

	&["Documentation", "Rust", "release"],

	&["tauri-codegen-assets"],
];
