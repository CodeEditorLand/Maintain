//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::String: encode strings and string arrays as pool references or JSON literals
//!
//! ## Contract
//!
//! - `Ref::Fn`: encode one string as its pool index or JSON literal.
//! - `RowRef::Fn`: encode one row string field as a pool reference, other JSON
//!   or `null`.
//! - `ArrayPositional::Fn`: encode one string-array field as a bracketed
//!   positional literal.
//!
//! ## Limits
//!
//! - Pure encoding only; `Row::Method` and `Pool::Line` own the tuple and pool
//!   assembly.
//!
//! Schema index: `String` declares its children and owns no definition of its
//! own.

pub mod ArrayPositional;

pub mod Ref;

pub mod RowRef;
