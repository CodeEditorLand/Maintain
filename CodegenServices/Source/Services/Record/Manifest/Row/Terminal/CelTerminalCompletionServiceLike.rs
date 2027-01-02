//! # CodegenServices::Services::Record::Manifest::Row::Terminal::CelTerminalCompletionServiceLike: the authored `CelTerminalCompletionServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelTerminalCompletionServiceLike`
//!   interface row verbatim from `Services.d.ts`: its name, kind, doc, fact
//!   reference, derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelTerminalCompletionServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelTerminalCompletionServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * Minimal `ITerminalCompletionService` shape. Registration is keyed by\n * extension identifier + provider id and accepts optional trigger characters.\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/terminalContrib/suggest/browser/terminalCompletionService.ts#ITerminalCompletionService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/terminalContrib/suggest/browser/terminalCompletionService.ts".to_string(),
			Line:Some(74),
			SourceSHA256:"e321474f65943ce8a2e9ef41e6096d86e16c6f1dac8fccc6bc79d56c6cfb6d95".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tregisterTerminalCompletionProvider: (\n\t\tExtensionIdentifier: string,\n\n\t\tID: string,\n\n\t\tProvider: unknown,\n\t\t...TriggerCharacters: string[]\n\t) => { dispose?: () => void };".to_string(),

				FactMember:Some("registerTerminalCompletionProvider".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
