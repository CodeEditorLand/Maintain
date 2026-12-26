//! # Build::Driver::Export::Store::Absent: Whether the store is absent or unseeded (no `Composition` rows yet).

/// Whether the store is absent or unseeded (no `Composition` rows yet).
///
/// An empty `Knowledge.redb` that another process created but never seeded is
/// treated like an absent store by the build: opening its reducer cascade would
/// fail with `no Active constraint row`, so the R17 store-less path applies.
pub(crate) fn Fn(Knowledge:&std::path::Path) -> bool {

	// R17: the store is legacy-only. Unless `LAND_STORE_LEGACY=1` the build
	// treats the store path as absent and uses the generated trees instead;
	// the store stays read-only/legacy.
	if !crate::Build::Contract::Fact::Legacy::Fn() {
		return true;
	}

	!Knowledge.is_file()

		|| Store::Contract::Composition::Read(Knowledge)
			.map(|Rows| Rows.is_empty())
			.unwrap_or(true)
}

use std::{collections::HashMap, path::PathBuf};

use crate::Build::Driver::{
	Export::{
		Bundle::{
			Bundle_Path::Fn as Bundle_Path,
			Distribution_Configured::Fn as Distribution_Configured,
			Find_App::Fn as Find_App,
			Find_Files::Fn as Find_Files,
			NonEmpty::Fn as NonEmpty,
			Tier::Fn as Tier,
		},
		Contract::Context::Struct as Context,
		Distribution::{
			Updater_Manifest::Fn as Updater_Manifest,
			Verify_Command::Fn as Verify_Command,
			Verify_Distribution::Fn as Verify_Distribution,
		},
		Hook::{
			Build::Fn as Build,
			Compile::Fn as Compile,
			Derive::Fn as Derive,
			Package::Fn as Package,
			Resolve::Fn as Resolve,
			Settle::Fn as Settle,
			Stage::Fn as Stage,
			Verify::Fn as Verify,
		},
		Pipeline::{Handler_For::Fn as Handler_For, Run::Fn as Run},
		Store::{
			Locked::Fn as Locked,
			Refresh_Derived::Fn as Refresh_Derived,
			Refresh_Store::Fn as Refresh_Store,
			Retry::Fn as Retry,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Fn as Absent;
