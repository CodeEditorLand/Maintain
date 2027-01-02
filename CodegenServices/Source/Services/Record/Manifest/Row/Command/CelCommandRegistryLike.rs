//! # CodegenServices::Services::Record::Manifest::Row::Command::CelCommandRegistryLike: the authored `CelCommandRegistryLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored `CelCommandRegistryLike` interface row
//!   verbatim from `Services.d.ts`: its name, kind, doc, fact reference,
//!   derivation, members and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelCommandRegistryLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelCommandRegistryLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/** The subset of `CommandsRegistry` the Sky bridge calls. */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/platform/commands/common/commands.ts#ICommandRegistry".to_string(),
			Symbol:"".to_string(),
			Module:"vs/platform/commands/common/commands.ts".to_string(),
			Line:Some(58),
			SourceSHA256:"984d4678241a6481952690fa6cffb0304896a5cd2c3cd84ad1b5fa56f8eb649b".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\t/** Register a command handler; the returned disposable unregisters it. */\n\tregisterCommand(\n\t\tID: string,\n\n\t\tHandler: (...Args: unknown[]) => unknown,\n\t): { dispose(): void };".to_string(),

				FactMember:Some("registerCommand".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
