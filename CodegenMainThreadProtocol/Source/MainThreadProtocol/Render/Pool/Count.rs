//! # CodegenMainThreadProtocol::MainThreadProtocol::Render::Pool::Count: count the repeated strings of the derived rows
//!
//! ## Contract
//!
//! - `AddString::Fn`, `RowStrings::Fn`, `ArrayStrings::Fn`,
//!   `ParameterStrings::Fn` and `ObjectStrings::Fn`: count strings in row
//!   fields, arrays, parameters and object fields.
//!
//! ## Limits
//!
//! - Pure counting only; `Build::Fn` owns building the pool state.
//!
//! Schema index: `Count` declares its children and owns no definition of its
//! own.

pub mod AddString;

pub mod ArrayStrings;

pub mod ObjectStrings;

pub mod ParameterStrings;

pub mod RowStrings;
