//! # Boundary::Contract: the Maintain boundary constants
//!
//! ## Contract
//!
//! - Declares `Plane`, `Owner`, `ForbiddenTokens`, `ElementForbiddenTokens`,
//!   `ForbiddenDeps`, `ElementForbiddenFiles`, `ForbiddenPackageTokens` and
//!   `ManifestName`.
//! - `MUST` keep every list here as the one source for its rule; `Scan`,
//!   `Manifest`, `Report` and `Elements` read these constants.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one constant.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ElementForbiddenFiles;

pub mod ElementForbiddenTokens;

pub mod ForbiddenDeps;

pub mod ForbiddenPackageTokens;

pub mod ForbiddenTokens;

pub mod ManifestName;

pub mod Owner;

pub mod Plane;
