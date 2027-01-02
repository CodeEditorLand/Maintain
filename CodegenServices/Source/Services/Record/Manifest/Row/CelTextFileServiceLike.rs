//! # CodegenServices::Services::Record::Manifest::Row::CelTextFileServiceLike: the authored `CelTextFileServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelTextFileServiceLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelTextFileServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelTextFileServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `ITextFileService` the Sky bridge calls to save by URI. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/services/textfile/common/textfiles.ts#ITextFileService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/services/textfile/common/textfiles.ts".to_string(),
			Line:Some(25),
			SourceSHA256:"9c23fbd414a2666f742ee0c6706627eae46145065bce197e973646bd967fd0fc".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Save the resource's working copy; resolves the saved URI or `undefined`. */\n\tsave?: (Resource: unknown, Options?: unknown) => Promise<unknown>;".to_string(),

				FactMember:Some("save".to_string()),
			},

			Member {
				TS:"\t/** Save the resource under a new target; resolves the target URI or `undefined` when cancelled. */\n\tsaveAs?: (\n\t\tSource: unknown,\n\n\t\tTarget?: unknown,\n\n\t\tOptions?: unknown,\n\t) => Promise<unknown>;".to_string(),

				FactMember:Some("saveAs".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
