//! # Tools::TauriSurface::Operation: the `Maintain Tools TauriSurface` operation dispatch (`Run`, `Generate`, `Verify`, `Certificate`)
//!
//! ## Contract
//!
//! - Schema index: declares the children `Certificate`, `Generate`, `Run`,
//!   `Verify`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: the `Maintain Tools TauriSurface` operation dispatch (`Run`,
//! `Generate`, `Verify`, `Certificate`).

pub mod Certificate;

pub mod Generate;

pub mod Run;

pub mod Verify;
