//! # Inventory: every manifest the policy lets a pass see, as a table
//!
//! ## Contract
//!
//! - `MUST` hold no definition and expose only `Fork`, `Manifest` and `Row`
//!   (mechanism: module declarations only).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Fork` owns fork listing,
//!   `Manifest` owns the inventory pass, and `Row` owns the row record.
//!
//! Schema index: this file declares its children and holds no definition.

pub mod Fork;

pub mod Manifest;

pub mod Row;
