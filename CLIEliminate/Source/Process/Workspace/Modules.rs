//! # CLIEliminate::Process::Workspace::Modules: every workspace script module the walk reaches
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Result::Type<Vec<ModuleRow>>`: walk `Root` with the
//!   shared CLI fence, collect every regular script file that is not a
//!   declaration file, read its text through `Hosted::Scan::File::Text`, and
//!   return one normalized `ModuleRow` per file in sorted walk order.
//! - Refuses an unreadable module as the runtime IO error (mechanism: `?`).

/// Every non-declaration script module under `Root`.
///
/// # Errors
///
/// Returns the runtime IO error when a module cannot be read.
pub(in crate::Process) fn Fn(
	Root: &std::path::Path,
) -> ::Generator::Runtime::Error::Result::ErrorResultType<
	Vec<Eliminate::Stage::TypeScript::Propagate::Module::ModuleRow>,
> {
	let Found = ::Runtime::Walk::Fn::Fn(
		Root,
		|Entry: &Entry| {
			match Entry.Name.to_str() {
				Some(Name) => ::Runtime::Walk::Skip::Keep::Fn(Name),

				None => true,
			}
		},
		|Entry: &Entry| Entry.File && IsScript(&Entry.Path),
	);

	let mut Rows = Vec::new();

	for Path in Found.Paths {
		let Text = Hosted::Scan::File::Text(&Path)?;

		Rows.push(
			Eliminate::Stage::TypeScript::Propagate::Module::ModuleRow {
				Path: super::Path::Encode(&Path),

				Text: (&*Text).to_string(),
			},
		);
	}

	Ok(Rows)
}

/// Whether a path is a non-declaration script file.
fn IsScript(Path: &std::path::Path) -> bool {
	let Name = Path.file_name().and_then(|Each| Each.to_str());

	match Name {
		Some(Name) => {
			match Name.ends_with(".d.ts")
				|| Name.ends_with(".d.mts")
				|| Name.ends_with(".d.cts")
			{
				true => return false,

				false => {},
			}
		},

		None => {},
	}

	matches!(
		Eliminate::Contract::Language::Of::Fn(Path),
		Some(
			Eliminate::Contract::Language::ContractLanguage::TS
				| Eliminate::Contract::Language::ContractLanguage::TSX
				| Eliminate::Contract::Language::ContractLanguage::JS
				| Eliminate::Contract::Language::ContractLanguage::JSX
		)
	)
}

use ::Runtime::Walk::Entry::WalkEntryRow as Entry;