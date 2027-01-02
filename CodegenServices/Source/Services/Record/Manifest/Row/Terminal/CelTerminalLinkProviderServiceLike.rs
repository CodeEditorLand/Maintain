//! # CodegenServices::Services::Record::Manifest::Row::Terminal::CelTerminalLinkProviderServiceLike: the authored `CelTerminalLinkProviderServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelTerminalLinkProviderServiceLike`
//!   interface row verbatim from `Services.d.ts`: its name, kind, doc, fact
//!   reference, derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelTerminalLinkProviderServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelTerminalLinkProviderServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * Minimal `ITerminalLinkProviderService` shape: one link provider can be\n * registered; the workbench invokes `provideLinks(instance, line)` for\n * hovered terminal lines. The returned provider object is owned by the\n * bridge, which forwards to Cocoon's `$provideLinks`/`$activateLink` routes.\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/terminalContrib/links/browser/links.ts#ITerminalLinkProviderService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/terminalContrib/links/browser/links.ts".to_string(),
			Line:Some(20),
			SourceSHA256:"f66e287241a744265aa2f47cff59d074303977e7e188ecacc665f47d7f43a25a".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tregisterLinkProvider: (Provider: unknown) => { dispose?: () => void };".to_string(),

				FactMember:Some("registerLinkProvider".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
