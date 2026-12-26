//! # Code::Form::Feature: propose a feature from the store's capabilities and routes
//!
//! ## Contract
//!
//! - `Fn(Store:&Path, Rest:&str) -> Result<(), String>`: propose a feature,
//!   element and rail for one declaration from the capabilities and routes the
//!   store holds.
//!
//! ## Limits
//!
//! - One leaf of `Code::Form`; the parent module owns the shared contract.

/// Propose a feature, element and rail for one declaration from the
/// capabilities and routes the store holds.
pub(crate) fn Fn(Store:&Path, Rest:&str) -> Result<(), String> {

	let Name = Rest.trim();

	if Name.is_empty() {
		println!("usage: feature <Name>");

		return Ok(());
	}

	let Each =
		M!(Let_Some(crate::Code::Lookup::One::Fn(Store, Name)?, Each, {
			println!(
				"hole: `{Name}` is not in the schema; cannot propose a feature"
			);

			return Ok(());
		}));

	let Capabilities = M!(Store::Contract::Capability::Read(Store) |> Default);

	let Routes = M!(Store::Contract::Route::Read(Store) |> Default);

	let Capability = Capabilities
		.iter()
		.find(|One| {
			One.ID == Each.Name || One.ID.eq_ignore_ascii_case(&Each.Name)
		})
		.map(|One| One.ID.clone());

	let mut Owner:Option<String> = None;

	let Matching_Routes:Vec<String> = Routes
		.iter()
		.filter(|One| {
			One.Handler == Each.Name
				|| One.Command.ends_with(&Each.Name)

				|| One.Command.contains(&Each.Name)
		})
		.map(|One| {
			if Owner.is_none() && !One.Owner.is_empty() {
				Owner = Some(One.Owner.clone());
			}

			format!("Route/{}", One.Command)
		})
		.collect();

	let Element = match &Owner {
		Some(Each) => Each.as_str(),

		None => {
			match Each.Module.as_str() {
				Module if Module.starts_with("vs/workbench/api") => "Cocoon",

				Module if Module.starts_with("vs/workbench") => "Sky",

				Module if Module.starts_with("vs/code") => "Mountain",

				Module if Module.starts_with("vs/platform") => "Wind",

				_ => "unknown",
			}
		},
	};

	let mut Rails:Vec<String> = Vec::new();

	match &Capability {
		Some(One) => {
			Rails.push(format!("Capability/{One}"));
		},

		None => {},
	}

	Rails.extend(Matching_Routes);

	println!(
		"proposed feature: Id={} Element={} Capability={} \
		 Reducer=Rail::Reduce Macro={}/Macro Checks=Rails_Current Rails={}",
		Each.Name,

		Element,

		Capability.unwrap_or_else(|| String::from("hole")),

		Element,

		if Rails.is_empty() { String::from("hole") } else { Rails.join(",") }
	);

	if Rails.is_empty() {
		println!(
			"  hole: no capability or route names this declaration yet; \
			 derive the rail first"
		);
	}

	Ok(())
}

use std::path::Path;
