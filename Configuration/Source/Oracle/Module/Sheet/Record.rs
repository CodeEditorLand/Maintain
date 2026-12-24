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

use oxc_span::Span;

use crate::Oracle::Record::Evidence::Struct as Evidence;
use crate::Oracle::Support::Hash::Fn as Hash;
use crate::Oracle::Support::LineOf::Fn as LineOf;
use crate::Oracle::Support::Slice::Fn as Slice;

use super::Struct;

impl Struct<'_> {
	/// The evidence for one span of this sheet.
	pub(crate) fn Record(&self, Span:Span) -> Evidence {
		Evidence {
			EndByte:Span.end,

			EndLine:LineOf(self.Text, Span.end),

			Path:self.Path.to_string(),

			Revision:self.Revision.to_string(),

			SourceSha256:self.Digest.clone(),

			SpanSha256:Hash(Slice(self.Text, Span).as_bytes()),

			StartByte:Span.start,

			StartLine:LineOf(self.Text, Span.start),
		}
	}
}
