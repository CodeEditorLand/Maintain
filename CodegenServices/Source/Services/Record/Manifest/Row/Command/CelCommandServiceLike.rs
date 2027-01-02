//! # CodegenServices::Services::Record::Manifest::Row::Command::CelCommandServiceLike: the authored `CelCommandServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelCommandServiceLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelCommandServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelCommandServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `ICommandService` the Sky bridge calls. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/platform/commands/common/commands.ts#ICommandService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/platform/commands/common/commands.ts".to_string(),
			Line:Some(22),
			SourceSHA256:"984d4678241a6481952690fa6cffb0304896a5cd2c3cd84ad1b5fa56f8eb649b".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Execute command `<ID>` with `<Args>`. */\n\texecuteCommand<T = unknown>(ID: string, ...Args: unknown[]): Promise<T>;".to_string(),

				FactMember:Some("executeCommand".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
