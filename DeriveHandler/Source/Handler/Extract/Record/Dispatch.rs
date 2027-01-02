//! # DeriveHandler::Handler::Extract::Record::Dispatch: Descriptor-backed handler target map and export verifier
//!
//! ## Contract
//!
//! - `Source`: owner label of the canonical handler-target metadata.
//! - `Pins() -> Result<BBTreeMap<String, String>, String>`: derives the ARRT
//!   module-path to exact-wire pin map from the canonical
//!   `Common::IPC::Descriptor::Table::Handler_Signatures()` rows.
//! - `Verify_Targets(Handlers) -> Result<(), String>`: verifies every
//!   `HandlerSignature` target resolves to exactly one extracted public handler
//!   export with the matching wire, and no pinned export disagrees with the
//!   Descriptor wire. Every listed target maps to one export; helper/prefix
//!   exports resolved through vocabulary/channel rows stay allowed.
//!
//! ## Limits
//!
//! - Reads only the canonical Descriptor metadata; never parses dispatcher
//!   source text. `CustomTarget` exports are verified by their owner once the
//!   named custom functions exist (task-347 follow-up).

/// Owner label of the canonical handler-target metadata.
pub const Source: &str = "Common::IPC::Descriptor::Table";

/// The handler target module path and export name for one wire/target string.
fn Split_Target(Wire: &str, Target: &str) -> Result<(String, String), String> {
	if Target.trim().is_empty() {
		return Err(format!("handler target for wire `{Wire}` is empty"));
	}

	// The dispatcher entrypoint target names its module file (`...::Fn`) and
	// exports `Fn` from that module; all other targets are `Module::Export`.
	if Wire == "MountainIPCInvoke" {
		return Ok((Target.to_string(), String::from("Fn")));
	}

	let Some((Module, Export)) = Target.rsplit_once("::") else {
		return Err(format!(
			"handler target `{Target}` for wire `{Wire}` has no module/export separator"
		));
	};

	if Module.trim().is_empty() || Export.trim().is_empty() {
		return Err(format!(
			"handler target `{Target}` for wire `{Wire}` has an empty module or export"
		));
	}

	Ok((Module.to_string(), Export.to_string()))
}

/// Derive the ARRT module-path to wire pins from Descriptor handler targets.
///
/// # Errors
///
/// Returns a message when a handler target is malformed or one module is
/// pinned to two different wires.
pub fn Pins() -> Result<BBTreeMap<String, String>, String> {
	let mut Out: BBTreeMap<String, String> = BBTreeMap::new();

	for (Wire, Target, Asyncness, _Context, _Arguments) in
		Common::IPC::Descriptor::Table::Handler_Signatures()
	{
		if !matches!(Asyncness, "Async" | "Sync") {
			return Err(format!(
				"handler signature for wire `{Wire}` has unknown asyncness `{Asyncness}`"
			));
		}

		let (Module, _Export) = Split_Target(Wire, Target)?;

		if let Some(Existing) = Out.get(&Module) {
			if *Existing != Wire {
				return Err(format!(
					"handler target module `{Module}` is pinned to two wires: `{Existing}` and `{Wire}`"
				));
			}

			continue;
		}

		let _ = Out.insert(Module, Wire.to_string());
	}

	Ok(Out)
}

/// Verify every Descriptor handler target resolves to exactly one extracted
/// export with the matching wire; also refuse a pinned export whose wire
/// disagrees with the Descriptor pin.
///
/// # Errors
///
/// Returns a message naming the wire/target when an export is missing,
/// duplicated, or resolves to a different wire.
pub fn Verify_Targets(
	Handlers: &[crate::Handler::Project::Handler::ProjectHandlerRow],
) -> Result<(), String> {
	for (Wire, Target, _Asyncness, _Context, _Arguments) in
		Common::IPC::Descriptor::Table::Handler_Signatures()
	{
		let (Module, Export) = Split_Target(Wire, Target)?;

		let Matches: Vec<&crate::Handler::Project::Handler::ProjectHandlerRow> =
			Handlers
				.iter()
				.filter(|Each| Each.Module == Module && Each.FunctionName == Export)
				.collect();

		match Matches.len() {
			0 => {
				return Err(format!(
					"handler target `{Target}` for wire `{Wire}` has no exported handler module `{Module}`"
				));
			},

			1 => {
				let Found = Matches[0];

				if Found.WireName.as_str() != Wire {
					return Err(format!(
						"handler target `{Target}` resolved wire `{}` but Descriptor declares `{Wire}`",
						Found.WireName
					));
				}
			},

			Many => {
				return Err(format!(
					"handler target `{Target}` for wire `{Wire}` matches {Many} exports"
				));
			},
		}
	}

	let Target_Pins = Pins()?;

	for Handler in Handlers {
		if Handler.Module.is_empty() {
			continue;
		}

		if let Some(Wire) = Target_Pins.get(&Handler.Module) {
			if Handler.WireName.as_str() != Wire.as_str() {
				return Err(format!(
					"pinned handler module `{}` resolved wire `{}` but Descriptor pins `{Wire}`",
					Handler.Module, Handler.WireName
				));
			}
		}
	}

	Ok(())
}

use bbtree::unsync::BBTreeMap;
