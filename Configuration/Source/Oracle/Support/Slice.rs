//! # Oracle::Support::Slice: the exact bytes of a span
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Span:Span) -> &str`: the exact bytes of a span, empty when
//!   the span is not on a boundary.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Support`; the parent module owns the shared contract.

/// The exact bytes of a span, empty when the span is not on a boundary.
pub(crate) fn Fn<'a>(Text:&'a str, Span:Span) -> &'a str {

	M!(Take_Some_Or(Text.get(Span.start as usize..Span.end as usize), It, ""))
}

use Syntactic::TypeScript::Oxc::Span;
