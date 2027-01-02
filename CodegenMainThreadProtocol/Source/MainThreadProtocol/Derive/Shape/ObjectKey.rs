//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape::ObjectKey: derive the dotted object key of a MainThread shape
//!
//! ## Contract
//!
//! - `Fn(Shape:&str) -> String`: derive the object key from `Shape::Core` and
//!   `Word::Parts`, falling back to the lowercase core when no parts exist.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape`; the parent
//!   module owns the shared contract.

/// Derive the dotted object key for a MainThread shape.
pub fn Fn(Shape: &str) -> String {
	let Core = Shape_Core(Shape);

	let Parts = Word_Parts(&Core);

	if Parts.is_empty() { Core.to_ascii_lowercase() } else { Parts.join(".") }
}

use crate::MainThreadProtocol::Derive::Shape::{
	ShapeCore::Fn as Shape_Core,
	WordParts::Fn as Word_Parts,
};
