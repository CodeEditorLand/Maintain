//! # ValidateModel::Parse::JSON: JSON and JavaScript literal helpers
//!
//! ## Contract
//!
//! - `Is_Js_Literal` reports whether a knowledge-DCE define value is a JSON or
//!   JavaScript literal; `Is_Number_Literal` is its numeric form helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

// ---------------------------------------------------------------------------
// JSON literal helper
// ---------------------------------------------------------------------------

pub mod Is_Js_Literal;
pub mod Is_Number_Literal;
