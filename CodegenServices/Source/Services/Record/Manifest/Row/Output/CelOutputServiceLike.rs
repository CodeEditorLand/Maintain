//! # CodegenServices::Services::Record::Manifest::Row::Output::CelOutputServiceLike: the authored `CelOutputServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelOutputServiceLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelOutputServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelOutputServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `IOutputService` the Sky bridge reads. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/services/output/common/output.ts#IOutputService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/services/output/common/output.ts".to_string(),
			Line:Some(76),
			SourceSHA256:"25cf73386b42fec89bce74ef1992f13e2088bcc26f6ac39746c3a01869f9eec5".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Return the live channel for `<ID>`. */\n\tgetChannel?(ID: string): CelOutputChannelLike | undefined;".to_string(),

				FactMember:Some("getChannel".to_string()),
			},

			Member {
				TS:"\t/** Reveal the Output view on `<ID>`. */\n\tshowChannel?(ID: string, PreserveFocus?: boolean): Promise<void> | void;".to_string(),

				FactMember:Some("showChannel".to_string()),
			},

			Member {
				TS:"\t/** List known channel descriptors. */\n\tgetChannelDescriptors?(): unknown[];".to_string(),

				FactMember:Some("getChannelDescriptors".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
