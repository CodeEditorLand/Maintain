//! # GeneratorRegistry::Generator::Source_Renderers: computed one-source renderer slice
//!
//! ## Contract
//!
//! - `Fn`: returns the process-lifetime one-element renderer slice for a
//!   declaration whose only renderer is its `Source`.
//!
//! ## Limits
//!
//! - Allocates once per declaration; called only from the row resolvers.

/// Return the one-element renderer slice for a declaration whose only renderer is `Source`.
pub(crate) fn Fn(Source: &'static str) -> &'static [&'static str] {
	Box::leak(vec![Source].into_boxed_slice())
}
