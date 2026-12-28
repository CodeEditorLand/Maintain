//! # Build::Resolution: the build transaction's resolved inputs
//!
//! ## Contract
//!
//! - Declares the host adapter resolution, the Route record, the shell variant
//!   and the product-name transforms.
//! - `MUST` each child own its definition and invariant.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only schema index.

pub mod Host;

pub mod Route;

pub mod WorkspaceTopology;

pub mod Profile_Descriptor;

pub mod Plan;

pub mod Variant;

pub mod Text;
