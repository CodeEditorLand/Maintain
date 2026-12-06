//! # Eliminate::Transform::Patch: one byte-range replacement
//!
//! ## What this is
//!
//! A start offset, an end offset and the text that replaces that range, plus
//! the collector that finds where one identifier appears in an expression.
//!
//! ## Why it exists
//!
//! The splice path never rewrites the whole file: it describes the edit as a
//! sorted list of non-overlapping ranges, which is what keeps every other
//! byte untouched.
//!
//! ## What it refuses
//!
//! - An overlapping range: `Apply` rejects the list.
//! - A byte offset beyond the source: `Apply` rejects the list.
//! - A silent truncation: a rejected list returns `None`.
//!
//! Implementation detail: `SpanCollector` walks an expression for every span
//! of one identifier; no other definition in the tree reads it.

use syn::visit::Visit;

/// A single byte-range replacement in the original source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Start byte offset in the original source, inclusive.
	pub Start:usize,

	/// End byte offset in the original source, exclusive.
	pub End:usize,

	/// Replacement text; an empty string deletes the range.
	pub Replacement:String,
}

/// Every span one identifier appears at inside an expression tree.
struct SpanCollector<'a> {
	/// The identifier to look for.
	Target:&'a str,

	/// Every span the identifier appears at, in visit order.
	Spans:Vec<proc_macro2::Span>,
}

impl<'a, 'ast> Visit<'ast> for SpanCollector<'a> {
	fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
		match Node.qself.is_none() {
			true => {
				match Node.path.get_ident() {
					Some(Identifier) => {
						match Identifier == self.Target {
							true => self.Spans.push(Identifier.span()),

							false => {},
						}
					},

					None => {},
				}
			},

			false => {},
		}
	}
}

pub mod Apply;

pub mod Range;

pub mod Span;
