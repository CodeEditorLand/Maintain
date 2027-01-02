//! # CodegenServices::Services::Record::Manifest::Row::Terminal::CelTerminalProfileServiceLike: the authored `CelTerminalProfileServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelTerminalProfileServiceLike` interface
//!   row verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelTerminalProfileServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelTerminalProfileServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * Minimal `ITerminalProfileService` shape: contributed profile providers are\n * looked up by `(extensionIdentifier, id)` and invoked through\n * `createContributedTerminalProfile(options)`.\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/terminal/common/terminal.ts#ITerminalProfileService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/terminal/common/terminal.ts".to_string(),
			Line:Some(68),
			SourceSHA256:"4eb7c765c3b42b577d726ff9edf62b35013fc3eddbbd72582f5331015fc22235".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tregisterTerminalProfileProvider: (\n\t\tExtensionIdentifier: string,\n\n\t\tID: string,\n\n\t\tProvider: unknown,\n\t) => { dispose?: () => void };".to_string(),

				FactMember:Some("registerTerminalProfileProvider".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
