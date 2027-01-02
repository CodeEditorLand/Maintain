//! # CodegenServices::Services::Record::Manifest::Row::Output::CelOutputChannelRegistryLike: the authored `CelOutputChannelRegistryLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelOutputChannelRegistryLike` interface
//!   row verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelOutputChannelRegistryLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelOutputChannelRegistryLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `IOutputChannelRegistry` the Sky bridge writes to. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/services/output/common/output.ts#IOutputChannelRegistry".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/services/output/common/output.ts".to_string(),
			Line:Some(245),
			SourceSHA256:"25cf73386b42fec89bce74ef1992f13e2088bcc26f6ac39746c3a01869f9eec5".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Register a channel descriptor; `IOutputService` then creates the live channel. */\n\tregisterChannel?(Descriptor: {\n\t\tid: string;\n\n\t\tlabel: string;\n\n\t\tlog: boolean;\n\t}): void;".to_string(),

				FactMember:Some("registerChannel".to_string()),
			},

			Member {
				TS:"\t/** Look up a descriptor. */\n\tgetChannel?(ID: string): unknown;".to_string(),

				FactMember:Some("getChannel".to_string()),
			},

			Member {
				TS:"\t/** List descriptors. */\n\tgetChannels?(): unknown[];".to_string(),

				FactMember:Some("getChannels".to_string()),
			},

			Member {
				TS:"\t/** Remove a channel. */\n\tremoveChannel?(ID: string): void;".to_string(),

				FactMember:Some("removeChannel".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
