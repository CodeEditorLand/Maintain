//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape::EventLike: test whether a method is event-like
//!
//! ## Contract
//!
//! - `Fn(Method:&str, Fact:&Store::Upstream::VSCodeProtocolMethod::Type) ->
//!   bool`: true when the fact is an event or the method name starts with
//!   `$emit`.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape`; the parent
//!   module owns the shared contract.

/// Tell whether an upstream method is event-like.
pub fn Fn(
	Method: &str,

	Fact: &Store::Upstream::VSCodeProtocolMethod::Type,
) -> bool {
	Fact.Event || Method.starts_with("$emit")
}
