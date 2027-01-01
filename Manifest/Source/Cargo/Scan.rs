//! # Manifest::Cargo::Scan: Scan category router
//!
//! ## Contract
//!
//! - Declares the `Scan` categories `Structure` (sections, headers, dependency
//!   lines, braces, splits and keys), `Values` (quotes, versions and inline
//!   tables); each category router declares its children from
//!   `Scan/<Child>.rs`.
//! - Restricted re-export contract: `pub(in crate::Cargo) use
//!   Structure::*;`, `pub(in crate::Cargo) use Values::*;` preserve
//!   every old path `Scan::<Child>` at the original visibility inside
//!   `crate::Cargo`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

mod Structure;

mod Values;

pub(in crate::Cargo) use Structure::*;

pub(in crate::Cargo) use Values::*;
