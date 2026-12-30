//! # DeriveImplementation::Implementation: the leaf-owned implementation ledger source paths
//!
//! ## Contract
//!
//! - `Path`: the one source-path table for every implementation ledger row
//!   (Common, Cocoon, Maintain, Mountain, Rest and Routes). The pure constants
//!   have no dependency on Maintain, so the CodegenSync::Sync leaf and the
//!   `Implementation` leaf crate read the same paths as
//!   `crate::Implementation::Path::<Family>::<Leaf>::Const`.
//! - `MUST` keep every path here a single authored constant; the
//!   `Implementation` leaf crate owns the derivation and ledger rows that
//!   consume these paths.
//!
//! ## Limits
//!
//! - Does not derive, read or validate any implementation row; the
//!   `Implementation` leaf crate (`::Implementation`) owns the ledger and its
//!   inputs.
//!
//! Schema index: `Implementation` declares the path table owned by the leaf.

pub mod Path;
