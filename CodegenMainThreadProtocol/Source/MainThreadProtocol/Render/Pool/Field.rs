//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Field: serialize JSON row fields for the positional rows
//!
//! ## Contract
//!
//! - `JSONRow::Fn`: serialize one JSON value compactly.
//! - `RowField::Fn`: serialize one named row field compactly, or `null`.
//!
//! ## Limits
//!
//! - Pure serialization only; the positional encoders own where the values are
//!   placed.
//!
//! Schema index: `Field` declares its children and owns no definition of its
//! own.

pub mod JSONRow;

pub mod RowField;
