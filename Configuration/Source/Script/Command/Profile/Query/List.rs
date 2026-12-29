//! # Script::Command::Profile::Query::List: List every build profile the configuration declares.

/// List every build profile the configuration declares.
pub(crate) fn Fn(LandRoot:&Path) -> Type<()> {
	let Config = crate::Script::Command::Profile::Source::Load::Fn(LandRoot)?;

	let mut Names:Vec<&String> = Config.Profiles.keys().collect();

	Names.sort();

	crate::Script::Command::Profile::Tables::Header::Fn(
		"Available Build Profiles",
	);

	println!();

	for Name in Names {
		let Entry = &Config.Profiles[Name];

		println!(
			"  {:<24} - {} [{}]",
			Name,
			Entry.Description.as_deref().unwrap_or("-"),
			Entry.Workbench.as_deref().unwrap_or("-")
		);
	}

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Configuration,
	Script::Contract::Action,
};
