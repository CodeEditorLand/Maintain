//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape::ShapeCore: strip the MainThread prefix, digits and Shape suffix
//!
//! ## Contract
//!
//! - `Fn(Shape:&str) -> String`: return the core shape name without the
//!   `MainThread` prefix, trailing digits or `Shape` suffix.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape`; the parent
//!   module owns the shared contract.

/// Strip the MainThread prefix, trailing digits and Shape suffix.
pub fn Fn(Shape: &str) -> String {
	let Without_Prefix = Shape.strip_prefix("MainThread").unwrap_or(Shape);

	let Without_Digits = Without_Prefix
		.trim_end_matches(|Character: char| Character.is_ascii_digit());

	Without_Digits.strip_suffix("Shape").unwrap_or(Without_Digits).to_string()
}
