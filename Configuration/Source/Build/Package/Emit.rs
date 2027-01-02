//! # Build::Package::Emit: portable package manifest leaves
//!
//! ## Contract
//!
//! - Thin router over the package-manifest leaves: `Outcome::Struct`,
//!   `Build_Info_For::Fn`, `Build_Manifest::Fn`, `Build_Manifest_With::Fn`,
//!   `Write_Manifest::Fn`, `Write_Manifest_With::Fn` and `Render_Manifest::Fn`.
//!   Behavior, order and written bytes are identical to the former single-file
//!   `Build::Package::Emit` module; consumers call the leaf paths.
//!
//! ## Limits
//!
//! - Declaration router only; each leaf owns one export.

pub mod Build_Info_For;

pub mod Build_Manifest;

pub(in crate::Build::Package) mod Build_Manifest_With;

pub mod Outcome;

pub mod Render_Manifest;

pub mod Write_Manifest;

pub(in crate::Build::Package) mod Write_Manifest_With;
