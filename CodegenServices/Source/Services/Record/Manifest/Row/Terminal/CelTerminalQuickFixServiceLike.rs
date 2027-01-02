//! # CodegenServices::Services::Record::Manifest::Row::Terminal::CelTerminalQuickFixServiceLike: the authored `CelTerminalQuickFixServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelTerminalQuickFixServiceLike`
//!   interface row verbatim from `Services.d.ts`: its name, kind, doc, fact
//!   reference, derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelTerminalQuickFixServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelTerminalQuickFixServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * Minimal `ITerminalQuickFixService` shape. The workbench calls\n * `provideTerminalQuickFixes(command, lines, options, token)` on the\n * registered provider when a contributed quick-fix selector matches.\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/terminalContrib/quickFix/browser/quickFix.ts#ITerminalQuickFixService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/terminalContrib/quickFix/browser/quickFix.ts".to_string(),
			Line:Some(16),
			SourceSHA256:"712ddec5965143ef2111a39b6eb505a0a7549c35537de2b7af529aef670bb501".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tregisterQuickFixProvider: (\n\t\tID: string,\n\n\t\tProvider: unknown,\n\t) => { dispose?: () => void };".to_string(),

				FactMember:Some("registerQuickFixProvider".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
