//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Field: read and build the derived row field values
//!
//! ## Contract
//!
//! - `Str::Fn`: read one string field from a JSON value.
//! - `Column::Fn`: build one typed derived-store column.
//! - `Params::Fn`: project one upstream method's parameters to JSON values.
//!
//! ## Limits
//!
//! - Pure field accessors only; `Rows::Fn` owns the derivation order and
//!   validation.
//!
//! Schema index: `Field` declares its children and owns no definition of its
//! own.

pub mod Column;

pub mod Params;

pub mod Str;
