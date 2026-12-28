//! # Codegen::Generator::SwallowRules::RenderMountain: render the Mountain SwallowMap Rust table
//!
//! ## Contract
//!
//! - `Fn(Providers:&[Store::Inventory::Provider::Type]) -> Result<String,
//!   String>`: render
//!   `Element/Mountain/Configuration/Source/Shim/SwallowMap/Rules.rs` from
//!   `Store::Inventory::Provider::Swallow_Rules::Fn` rows, applying only the
//!   typed `MountainException::Const` differences (`search:` omitted, `output:`
//!   redirected to `Output`).
//! - `MUST` project every other Common row verbatim, in the sorted order the
//!   shared projection returns, with the `use` block at the end of the file
//!   (mechanism: one loop over the derived rows and one footer).
//! - `MUST` refuse an exception whose pattern has no Common row (mechanism:
//!   pattern loop before rendering).
//! - Refuses an unsupported action or redirect target as a plain `String`
//!   rather than emitting a table Mountain cannot compile.
//!
//! ## Limits
//!
//! - Does not validate the providers; `Fn::Fn` owns that loop.
//! - Does not parse the rendered Rust; `Fn::Fn` parses it with `syn`.
//! - Does not write or compare the file.

/// Render the Mountain `SwallowMap::Rules` Rust table from the provider rows.
///
/// # Errors
///
/// Returns a plain `String` when a typed exception is stale or a projected row
/// names an action or redirect target the Mountain enum does not carry.
pub fn Fn(
	Providers:&[Store::Inventory::Provider::Type],
) -> Result<String, String> {

	let Rows = Store::Inventory::Provider::Swallow_Rules::Fn(Providers);

	for Exception in super::MountainException::Const {
		let Pattern:&str = match Exception {
			super::MountainException::Enum::Omit { Pattern, .. } => *Pattern,

			super::MountainException::Enum::Redirect { Pattern, .. } => {
				*Pattern
			},
		};

		if !Rows.iter().any(|(Row_Pattern, ..)| Row_Pattern.as_str() == Pattern)

		{
			return Err(format!(
				"swallow rules: Mountain exception `{Pattern}` has no row in Common Route::Swallow"
			));
		}
	}

	let mut Out = String::from(
		"//! # LibraryMountain::Shim::SwallowMap::Rules: built-in rule table\n//!\n//! ## Contract\n//!\n//! - `Const`: built-in rule table generated from Common's `Route::Swallow`\n//!   declaration; checked in order; first match wins. No match defaults to\n//!   `Passthrough -> None`.\n//! - `MUST NOT` be edited by hand: `Maintain Codegen SwallowRules` writes this\n//!   file.\n//!\n//! ## Limits\n//!\n//! - Private to `SwallowMap`; the table is not exposed to consumers.\n//! - Mountain's justified differences from Common are listed below; every other\n//!   row is the verbatim Common projection.\n\n// Mountain exceptions applied to Common Route::Swallow:\n",
	);

	for Exception in super::MountainException::Const {
		match Exception {
			super::MountainException::Enum::Omit { Pattern, Reason } => {
				Out.push_str(&format!("// - omitted `{Pattern}`: {Reason}\n"));
			},

			super::MountainException::Enum::Redirect {
				Pattern,

				Target,

				Reason,
			} => {
				Out.push_str(&format!(
					"// - `{Pattern}` -> `{Target}`: {Reason}\n"
				));
			},
		}
	}

	Out.push_str("\npub(super) static Const:&[Rule::Struct] = &[\n");

	for (Pattern, Action, Redirect) in &Rows {
		let mut Omit = false;

		let mut Target:&str = Redirect.as_str();

		for Exception in super::MountainException::Const {
			match Exception {
				super::MountainException::Enum::Omit {
					Pattern: Exception_Pattern,
					..
				} => {
					if *Exception_Pattern == Pattern.as_str() {
						Omit = true;
					}
				},

				super::MountainException::Enum::Redirect {
					Pattern: Exception_Pattern,

					Target: Exception_Target,
					..
				} => {
					if *Exception_Pattern == Pattern.as_str() {
						Target = *Exception_Target;
					}
				},
			}
		}

		if Omit {
			continue;
		}

		let Action_Path = match Action.as_str() {
			"SWALLOW" => "Swallow",

			"DISCARD" => "Discard",

			"PASSTHROUGH" => "Passthrough",

			Other => {
				return Err(format!(
					"swallow rules: unsupported Mountain action `{Other}` for `{Pattern}`"
				));
			},
		};

		let Target_Path = match Target {
			"Wind" | "Cocoon" | "Mountain" | "Output" | "Sky" | "None" => {
				Target
			},

			Other => {
				return Err(format!(
					"swallow rules: unsupported Mountain redirect target `{Other}` for `{Pattern}`"
				));
			},
		};

		Out.push_str(&format!(
			"\tRule::Struct {{\n\t\taction:SwallowAction::Enum::{Action_Path},\n\n\t\tpattern:{Pattern:?},\n\n\t\tTarget:RedirectTarget::Enum::{Target_Path},\n\t}},\n"
		));
	}

	Out.push_str("];\n\nuse super::{RedirectTarget, Rule, SwallowAction};\n");

	Ok(Out)
}
