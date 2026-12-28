//! # Manifest::Cargo::Scan::Quoted: The version a bare string value holds.
//!
//! ## Contract
//!
//! - `Fn`: The version a bare string value holds.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Cargo::Scan`; the parent module owns the shared
//!   contract.

/// The version a bare string value holds.
pub fn Fn(Rest:&str) -> Option<String> {

	let Body = Rest.strip_prefix(crate::Manifest::Cargo::Scan::Quote::Const)?;

	let End = Body.find(crate::Manifest::Cargo::Scan::Quote::Const)?;

	Some(Body[..End].to_string())
}
