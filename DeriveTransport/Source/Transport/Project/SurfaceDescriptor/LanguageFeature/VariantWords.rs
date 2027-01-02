//! # DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature::VariantWords: the lowercase words of one provider-type variant
//!
//! ## Contract
//!
//! - `Fn(Variant) -> Vec<String>`: the lowercase words of one provider-type
//!   variant through `SplitWords::Fn`.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature`;
//!   the parent module owns the shared contract.

/// The lowercase words of one provider-type variant.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Variant: &str,
) -> Vec<String> {
	SplitWords::Fn(Variant)
}

use super::SplitWords;
