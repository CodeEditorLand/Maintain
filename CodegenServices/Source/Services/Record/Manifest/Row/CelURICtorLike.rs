//! # CodegenServices::Services::Record::Manifest::Row::CelURICtorLike: the authored `CelURICtorLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelURICtorLike` interface row verbatim
//!   from `Services.d.ts`: its name, kind, doc, fact reference, derivation,
//!   members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelURICtorLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelURICtorLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of VS Code's `URI` class the Sky bridge calls. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/base/common/uri.ts#URI".to_string(),
			Symbol:"".to_string(),
			Module:"vs/base/common/uri.ts".to_string(),
			Line:Some(102),
			SourceSHA256:"c2460b3bd03c2a9d49e2069fb55141a45c67709cf9d686a4ff385dfb9fb04a70".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Build a `file:` URI. */\n\tfile(Path: string): unknown;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\t/** Parse a URI string. */\n\tparse(Value: string, Strict?: boolean): unknown;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\t/** Build a URI from components. */\n\tfrom(Components: Record<string, unknown>): unknown;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\t/** Revive a serialized `URIComponents` value. */\n\trevive?(Value: unknown): unknown;".to_string(),

				FactMember:None,
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
