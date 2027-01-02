//! # Tools::TauriSurface::Manifest::Input: declared input roots, fingerprint files, certificate input rows and the fact-section digest
//!
//! ## Contract
//!
//! - Schema index: declares the children `Files`, `Roots`, `Rows`, `Section`;
//!   holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: declared input roots, fingerprint files, certificate input rows and
//! the fact-section digest.

pub mod Files;

pub mod Roots;

pub mod Rows;

pub mod Section;
