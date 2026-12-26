//! # Build::Transaction::Mountain::Registry::EmitRouteRegistration: Emit the route registration into `Generated()`.

/// Emit the route registration into `Generated()`.
///
/// # Errors
///
/// Returns an error when the store cannot be read or the table cannot be
/// written.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {

	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	if !crate::Build::Contract::Fact::Legacy::Fn() || !Knowledge.is_file() {
		println!(
			"note: registry store absent or legacy disabled; keeping existing \
			 Generated routes"
		);

		return Ok(());
	}

	let Dir = Generated();

	let Outputs = Reactor::Route_Outputs();

	Reactor::Run(
		"route-registration",

		Knowledge,

		&Dir,

		&Outputs,

		Directives,

		|Directives| {
			Constructive::Emit::Cfg::Emit_Route_Registration::Fn(
				Directives,

				Knowledge,

				Some(&Dir),
			)
			.map(|_| 0)
		},
	)
	.map(|_| ())
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use super::SettleRegistries::Reactor;

use self::Fn as EmitRouteRegistration;

use crate::Build::Transaction::Mountain::{
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Prepare_Frontend::Fn as Prepare_Frontend,
		Require_Fact::Fn as Require_Fact,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
	Registry::{
		SettleExpandedRegistries::Fn as SettleExpandedRegistries,
		SettleRegistries::Fn as SettleRegistries,
	},
};
