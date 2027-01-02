//! # Configuration::Profile::CLI::Inspect::Dispatch: one dispatch for shared profile inspection commands
//!
//! ## Contract
//!
//! - `Fn(Command, Environment_Override, Config, Mode)`: dispatch one shared
//!   profile-inspection command (`ListProfiles`, `ShowProfile`,
//!   `ValidateProfile`, `Resolve`) through `Build::Resolution::Plan::Resolve::Fn`
//!   and the profile presentation owners.
//! - `Mode::Build` keeps the build titles (`Land Build System - Available
//!   Profiles`), two-space/four-space indents, Bundlers=true, route-profile
//!   suffix after List, `Route_Show` for Show/Resolve and Build Command +
//!   workbench checks for Validate.
//! - `Mode::Run` keeps the run titles (`Land Run System - Available
//!   Profiles`), single-space indents, Bundlers=false, and `Inspect`
//!   Show/Validate/Resolve rendering with no Route_Profiles suffix.
//!
//! ## Limits
//!
//! - Does not parse CLI flags; `CLI::Build::Verb` and
//!   `CLI::Run::Contract::Verb` flatten the shared `Selection` args and map to
//!   the typed `Command`.
//! - Unique Build/Run verbs stay in their own dispatchers.

/// Dispatch one shared profile-inspection command in Build or Run mode.
pub fn Fn(
	Command: Command,

	Environment_Override: &[(String, String)],

	Config: &Configuration::MaintainConfigurationRow,

	Mode: Mode,
) -> ErrorResultType<()> {
	match (Mode, Command) {
		(
			Mode::Build,
			Command::ListProfiles { Verbose },
		) => {
			crate::Configuration::Profile::CLI::Present::List::Fn(
				"Land Build System - Available Profiles",
				Config,
				Verbose,
				"  ",
				"    ",
				true,
			)?;

			crate::Build::Driver::CLI::Resolve::Route_Profiles::Fn(Config)
		},

		(Mode::Run, Command::ListProfiles { Verbose }) => {
			crate::Configuration::Profile::CLI::Present::List::Fn(
				"Land Run System - Available Profiles",
				Config,
				Verbose,
				" ",
				" ",
				false,
			)
		},

		(Mode::Build, Command::ShowProfile { Profile }) => {
			crate::Build::Driver::CLI::Resolve::Route_Show::Fn(
				&Profile,
				Config,
				Environment_Override,
			)
		},

		(Mode::Run, Command::ShowProfile { Profile }) => {
			let Context = Resolve_Context(&Profile, Config, Environment_Override)?;

			crate::Configuration::Profile::CLI::Inspect::Show::From_Plan(
				&Context, Config, " ", false, false,
			)
		},

		(Mode::Build, Command::ValidateProfile { Profile }) => {
			let Context = Resolve_Context(&Profile, Config, Environment_Override)?;

			crate::Configuration::Profile::CLI::Inspect::Validate::From_Plan(
				&Context, Config, "  ", true,
			)
		},

		(Mode::Run, Command::ValidateProfile { Profile }) => {
			let Context = Resolve_Context(&Profile, Config, Environment_Override)?;

			crate::Configuration::Profile::CLI::Inspect::Validate::From_Plan(
				&Context, Config, " ", false,
			)
		},

		(Mode::Build, Command::Resolve { Profile, Format }) => {
			crate::Build::Driver::CLI::Resolve::Route_Show::Resolve(
				&Profile,
				Config,
				Environment_Override,
				&Format,
			)
		},

		(Mode::Run, Command::Resolve { Profile, Format }) => {
			let Context = Resolve_Context(&Profile, Config, Environment_Override)?;

			crate::Configuration::Profile::CLI::Inspect::Resolve::With_Format_From_Plan(
				&Context, " ", false, &Format,
			)
		},
	}
}

fn Resolve_Context(
	Profile: &str,

	Config: &Configuration::MaintainConfigurationRow,

	Environment_Override: &[(String, String)],
) -> ErrorResultType<crate::Build::Resolution::Plan::Context::Struct> {
	let LandRoot = ::Runtime::Root::Fn::Fn()?;

	crate::Build::Resolution::Plan::Resolve::Fn(
		&LandRoot,
		Profile,
		Environment_Override,
		&[],
		Config,
	)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{
	Configuration,
	Configuration::Profile::CLI::Selection::{Command, Mode},
};
