//! # Knowledge::Claim::Declared: the needs the build declares
//!
//! ## Contract
//!
//! - `Const:&[(&str, &str, &str, &str)]`: the needs the build declares as
//!   `(Element, From, Kind, Variant)`.
//!
//! ## Limits
//!
//! - Carries one need (`Mountain` from `Sky`, `Pages`, empty variant);
//!   `Declare_All::Fn` does not discover needs.

/// The needs the build declares: `(Element, From, Kind, Variant)`.
pub(in crate::Knowledge) const Const:&[(&str, &str, &str, &str)] =
	&[("Mountain", "Sky", "Pages", "")];
