//! # Tools::TauriSurface::Command::Resolve: resolve every registered handler entry to its wire command name.
//!
//! ## Contract
//!
//! - `Fn`: Resolve every registered handler entry to its wire command name.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Resolve every registered handler entry to its wire command name.
///
/// # Errors
///
/// Returns a message when a command source cannot be read, a handler has no
/// `#[tauri::command]` definition, or one handler resolves to conflicting
/// wire names.
pub fn Fn(
	Root: &std::path::Path,

	CommandSources: &[String],
) -> Result<Vec<RegisteredCommand>, String> {
	let Index = IndexTauriCommands(Root, &Root.join(MOUNTAIN_SOURCE))?;

	let mut Registered = Vec::new();

	for SourceRelative in CommandSources {
		let Source = Hosted::Scan::File::Text(&Root.join(SourceRelative))
			.map_err(|Cause| format!("{SourceRelative}: {Cause}"))?;

		for Entry in ParseGenerateHandler(&Source)? {
			let Some(Definitions) = Index.get(&Entry.Fn_Name) else {
				return Err(format!(
					"{SourceRelative}: no #[tauri::command] definition found for registered handler {}",
					Entry.Fn_Name
				));
			};

			if Definitions.is_empty() {
				return Err(format!(
					"{SourceRelative}: no #[tauri::command] definition found for registered handler {}",
					Entry.Fn_Name
				));
			}

			let Wires = Definitions
				.iter()
				.map(|Each| Each.Wire.clone())
				.collect::<BBTreeSet<_>>();

			if Wires.len() != 1 {
				return Err(format!(
					"{SourceRelative}: handler {} resolves to conflicting wire names: {}",
					Entry.Fn_Name,
					Wires.into_iter().collect::<Vec<_>>().join(", ")
				));
			}

			Registered.push(RegisteredCommand {
				Fn_Name: Entry.Fn_Name,

				Wire: Wires.into_iter().next().unwrap_or_default(),

				Cfg: Entry.Cfg,

				Path: Entry.Path,
			});
		}
	}

	Ok(Registered)
}

use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface::Command::Index::Fn as IndexTauriCommands;
use crate::Tools::TauriSurface::Command::Parse::Handler::Fn as ParseGenerateHandler;
use crate::Tools::TauriSurface::Command::Row::RegisteredCommand::Struct as RegisteredCommand;
use crate::Tools::TauriSurface::Constant::Source::MountainSource::Const as MOUNTAIN_SOURCE;
