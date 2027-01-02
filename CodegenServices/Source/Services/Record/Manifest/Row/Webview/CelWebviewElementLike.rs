//! # CodegenServices::Services::Record::Manifest::Row::Webview::CelWebviewElementLike: the authored `CelWebviewElementLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelWebviewElementLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelWebviewElementLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelWebviewElementLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `IWebviewElement` the inset view-zone host calls. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/webview/browser/webview.ts#IWebviewElement".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/webview/browser/webview.ts".to_string(),
			Line:Some(306),
			SourceSHA256:"d79f1f374c066e72df1689464506868e3ea7c1485cabf77d344cf89f7e16ea23".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tmountTo?(DomNode: HTMLElement, Window: unknown): void;".to_string(),

				FactMember:Some("mountTo".to_string()),
			},

			Member {
				TS:"\tsetHtml?(Html: string): void;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tpostMessage?(\n\t\tMessage: unknown,\n\n\t\tTransfer?: readonly ArrayBuffer[],\n\t): Promise<boolean> | void;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tcontentOptions?: Record<string, unknown>;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tonMessage?(\n\t\tListener: (Event: { message?: unknown }) => void,\n\t): { dispose?(): void } | void;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tdispose?(): void;".to_string(),

				FactMember:None,
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
