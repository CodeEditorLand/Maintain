//! # CodegenServices::Services::Record::Manifest::Row::Message::MessageActionPayload: the authored `MessageActionPayload` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `MessageActionPayload` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `MessageActionPayload` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"MessageActionPayload".to_string(),

		Kind:"Interface".to_string(),

		Doc:"".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/api/common/extHost.protocol.ts#MainThreadMessageOptions".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/api/common/extHost.protocol.ts".to_string(),
			Line:Some(648),
			SourceSHA256:"09290a90249789825d352578d19b153b6db48c3e3744df71abd366f3f3fe02a6".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tMessage?: string;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tmessage?: string;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tSeverity?: string;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tseverity?: string;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tActions?: Array<{ title: string }>;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tactions?: Array<{ title: string }>;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\t/** Supporting text shown by the modal prompt (`MainThreadMessageOptions.detail`). */\n\tdetail?: string;".to_string(),

				FactMember:Some("detail".to_string()),
			},

			Member {
				TS:"\tDetail?: string;".to_string(),

				FactMember:Some("detail".to_string()),
			},

			Member {
				TS:"\t/** Render the message as a modal dialog instead of a notification toast. */\n\tmodal?: boolean;".to_string(),

				FactMember:Some("modal".to_string()),
			},

			Member {
				TS:"\tModal?: boolean;".to_string(),

				FactMember:Some("modal".to_string()),
			},

			Member {
				TS:"\t/** Optional dialog title (`MainThreadMessageOptions` extensions). */\n\ttitle?: string;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\tTitle?: string;".to_string(),

				FactMember:None,
			},

			Member {
				TS:"\t/** Extension attribution (`MainThreadMessageOptions.source`). */\n\tsource?: { identifier?: { value?: string }; id?: string; label?: string };".to_string(),

				FactMember:Some("source".to_string()),
			},

			Member {
				TS:"\tSource?: { identifier?: { value?: string }; id?: string; label?: string };".to_string(),

				FactMember:Some("source".to_string()),
			},

			Member {
				TS:"\tuseCustom?: boolean;".to_string(),

				FactMember:Some("useCustom".to_string()),
			},

			Member {
				TS:"\tnotificationId?: string;".to_string(),

				FactMember:Some("notificationId".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
