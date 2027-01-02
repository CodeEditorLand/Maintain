//! # ValidateModel::Parse::Define: build-time define table and flags extractors
//!
//! ## Contract
//!
//! - `Define_Row`, `Extract_Rust_Define_Table`, `Define_Table_Visitor` and
//!   `Extract_Define_Table` own the define-table rows.
//! - `Resolve` owns the `ResolveDefines` flags and helper predicates.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Define_Row;
pub mod Extract_Rust_Define_Table;
pub mod Define_Table_Visitor;
pub mod Extract_Define_Table;
pub mod Resolve;
