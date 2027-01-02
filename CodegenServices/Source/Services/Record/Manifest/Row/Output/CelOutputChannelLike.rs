//! # CodegenServices::Services::Record::Manifest::Row::Output::CelOutputChannelLike: the authored `CelOutputChannelLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelOutputChannelLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelOutputChannelLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelOutputChannelLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `IOutputChannel` the Sky bridge writes to. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/services/output/common/output.ts#IOutputChannel".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/services/output/common/output.ts".to_string(),
			Line:Some(161),
			SourceSHA256:"25cf73386b42fec89bce74ef1992f13e2088bcc26f6ac39746c3a01869f9eec5".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Append text. */\n\tappend?(Text: string): void;".to_string(),

				FactMember:Some("append".to_string()),
			},

			Member {
				TS:"\t/** Clear the channel. */\n\tclear?(): void;".to_string(),

				FactMember:Some("clear".to_string()),
			},

			Member {
				TS:"\t/** Replace the content. */\n\treplace?(Text: string): void;".to_string(),

				FactMember:Some("replace".to_string()),
			},

			Member {
				TS:"\t/** Dispose the channel. */\n\tdispose?(): void;".to_string(),

				FactMember:Some("dispose".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
