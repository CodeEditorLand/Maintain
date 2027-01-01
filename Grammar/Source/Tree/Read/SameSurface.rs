//! # Grammar::Tree::Read::SameSurface: whether a surface is a row or its method tile
//!
//! ## Contract
//!
//! - `Fn(Row:&str, Surface:&str) -> bool`: whether `Surface` is `Row` itself or
//!   a method tile of the shape `Row` (`<Row>/$<method>`).
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Tree::Read`; the parent module owns the shared
//!   contract.

/// Whether `Surface` is `Row` itself or a method tile of the shape `Row`
/// (`<Row>/$<method>`).
pub(crate) fn Fn(Row: &str, Surface: &str) -> bool {
	Row == Surface
		|| Surface.strip_prefix(Row).is_some_and(|Rest| Rest.starts_with("/$"))
}
