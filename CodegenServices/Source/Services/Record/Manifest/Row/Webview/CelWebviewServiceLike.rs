//! # CodegenServices::Services::Record::Manifest::Row::Webview::CelWebviewServiceLike: the authored `CelWebviewServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelWebviewServiceLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelWebviewServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelWebviewServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * The subset of `IWebviewService` the Sky editor bridge uses to paint\n * extension editor insets. `createWebviewElement` returns an\n * `IWebviewElement` (`mountTo`, `setHtml`, `postMessage`, `contentOptions`,\n * `onMessage`, `dispose`).\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/webview/browser/webview.ts#IWebviewService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/webview/browser/webview.ts".to_string(),
			Line:Some(40),
			SourceSHA256:"d79f1f374c066e72df1689464506868e3ea7c1485cabf77d344cf89f7e16ea23".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** The currently focused webview. */\n\treadonly activeWebview?: unknown;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Every live webview. */\n\treadonly webviews?: Iterable<unknown>;".to_string(),

				FactMember:Some("readonly".to_string()),
			},

			Member {
				TS:"\t/** Create a basic webview element (vanilla `MainThreadEditorInsets` path). */\n\tcreateWebviewElement?(InitInfo: {\n\t\treadonly title: string | undefined;\n\n\t\treadonly options: Record<string, unknown>;\n\n\t\treadonly contentOptions: Record<string, unknown>;\n\n\t\treadonly extension:\n\t\t\t{ readonly id?: unknown; readonly location?: unknown } | undefined;\n\t}): CelWebviewElementLike;".to_string(),

				FactMember:Some("createWebviewElement".to_string()),
			},

			Member {
				TS:"\t/** Create a lazily created webview overlay. */\n\tcreateWebviewOverlay?(InitInfo: Record<string, unknown>): unknown;".to_string(),

				FactMember:Some("createWebviewOverlay".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
