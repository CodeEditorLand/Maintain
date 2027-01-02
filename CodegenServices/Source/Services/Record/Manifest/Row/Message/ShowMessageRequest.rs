//! # CodegenServices::Services::Record::Manifest::Row::Message::ShowMessageRequest: the authored `ShowMessageRequest` derived row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `ShowMessageRequest` derived row verbatim
//!   from `Services.d.ts`: its name, kind, doc, fact reference, derivation,
//!   members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `ShowMessageRequest` derived manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"ShowMessageRequest".to_string(),

		Kind:"Derived".to_string(),

		Doc:"".to_string(),

		Fact:None,

		Derived:Some(Derived {
			From:vec![
				FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/api/common/extHost.protocol.ts#MainThreadMessageOptions".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/api/common/extHost.protocol.ts".to_string(),
					Line:Some(648),
					SourceSHA256:"09290a90249789825d352578d19b153b6db48c3e3744df71abd366f3f3fe02a6".to_string(),
				},
			],

			Why:"Bridge request envelope for MainThreadMessageOptions; Sky accepts PascalCase and camelCase payload keys.".to_string(),
		}),

		Members:vec![
			Member {
				TS:"\tRequestIdentifier?: string;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tPayload?: {\n\t\tSeverity?: string;\n\n\t\tseverity?: string;\n\n\t\tMessage?: string;\n\n\t\tmessage?: string;\n\n\t\tOptions?: MessageActionPayload;\n\n\t\toptions?: MessageActionPayload;\n\n\t\t/** Sibling ext-host message options emitted by `Window.ShowMessage`. */\n\t\tMessageOptions?: MessageActionPayload;\n\n\t\tmessageOptions?: MessageActionPayload;\n\t};".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tseverity?: string;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tmessage?: string;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tactions?: string[];".to_string(),

				FactMember:None,
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::Derived::RecordDerived as Derived;
use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
