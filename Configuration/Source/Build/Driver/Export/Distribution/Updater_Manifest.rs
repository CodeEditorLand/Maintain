//! # Build::Driver::Export::Distribution::Updater_Manifest: The updater manifest path for the configured tier, when a bundle root

/// The updater manifest path for the configured tier, when a bundle root
/// exists.
pub(crate) fn Fn(Context:&Context) -> Option<PathBuf> {

	let Level = Tier(Context);

	[
		Context.Root.join(format!("Element/Mountain/Target/{Level}/bundle")),

		Context.Root.join(format!("Target/{Level}/bundle")),
	]
	.iter()
	.find(|Each| Each.is_dir())
	.map(|Each| Each.join("updater").join("latest.json"))
}

use std::path::PathBuf;

use crate::Build::Driver::{
	Export::{
		Bundle::{
			Tier::Fn as Tier,
		},
		Contract::Context::ContractContextRowType as Context,
		Hook::{
			Build::Fn as Build,
		},
	},
};

use self::Fn as Updater_Manifest;
