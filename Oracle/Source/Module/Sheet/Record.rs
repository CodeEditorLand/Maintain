//! # Oracle::Module::Sheet::Record: the evidence for one span of this sheet
//!
//! ## Contract
//!
//! - `Struct::Record(&self, Span:Span) -> Evidence`: the evidence for one span
//!   of this sheet.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Module::Sheet`; the parent module owns the shared
//!   contract.

impl ModuleSheet<'_> {
	/// The evidence for one span of this sheet.
	pub fn Record(&self, Span: Span) -> Evidence {
		Evidence {
			EndByte: Span.end,

			EndLine: LineOf(self.Text, Span.end),

			Path: self.Path.to_string(),

			Revision: self.Revision.to_string(),

			SourceSHA256: self.Digest.clone(),

			SpanSHA256: Hash(Slice(self.Text, Span).as_bytes()),

			StartByte: Span.start,

			StartLine: LineOf(self.Text, Span.start),
		}
	}
}

use Syntactic::TypeScript::Oxc::Span;

use crate::{
	Record::Evidence::RecordEvidence as Evidence,
	Support::{Hash::Fn as Hash, LineOf::Fn as LineOf, Slice::Fn as Slice},
};
use super::ModuleSheet;
