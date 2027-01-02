//! # Tools::TauriSurface::Manifest: the typed surface manifest, its fingerprint inputs and the provenance certificate
//!
//! ## Contract
//!
//! - Schema index: declares the children `Certificate`, `Derive`, `From`,
//!   `Input`, `JSON`, `Row`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: the typed surface manifest, its fingerprint inputs and the
//! provenance certificate.

pub mod Certificate;

pub mod Derive;

pub mod From;

pub mod Input;

pub mod JSON;

pub mod Row;
