//! # Derive::IPC::Extract::Slice: The source text one span covers.
//!
//! ## Contract
//!
//! - `Fn`: The source text one span covers.
//!
//! ## Limits
//!
//! - One leaf of `Derive::IPC::Extract`; the parent module owns the shared
//!   contract.

/// The source text one span covers.
pub(crate) fn Fn(Text:&str, Span:oxc_span::Span) -> String {

	Text[Span.start as usize..Span.end as usize].to_string()
}

use oxc_span::GetSpan;
