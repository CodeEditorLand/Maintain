//! # Gate::Check::Contract::Reports: Reports category router
//!
//! ## Contract
//!
//! - Declares the `Reports` children of `Gate::Check::Contract`:
//!   `Store_Emit`, `Report_Error_Line`, `Declarations`, `Composite_Pure`;
//!   each is read from `Contract/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Store_Emit.rs"]
pub(in crate::Gate) mod Store_Emit;

#[path = "Report_Error_Line.rs"]
pub(in crate::Gate) mod Report_Error_Line;

#[path = "Declarations.rs"]
pub(in crate::Gate) mod Declarations;

#[path = "Composite_Pure.rs"]
pub(in crate::Gate) mod Composite_Pure;
