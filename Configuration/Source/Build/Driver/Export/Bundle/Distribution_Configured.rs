//! # Build::Driver::Export::Bundle::Distribution_Configured: Whether the configuration asks for any distribution behaviour.

/// Whether the configuration asks for any distribution behaviour.
pub(crate) fn Fn(Context:&Context) -> bool {

	let Some(Binary) = &Context.Config.Binary else {
		return false;
	};

	Binary.Sign.as_ref().is_some_and(|Each| {
		Each.MacOS.as_ref().is_some_and(|Each| NonEmpty(&Each.Identity))

			|| Each.Windows.as_ref().is_some_and(|Each| {
				NonEmpty(&Each.Certificate) || NonEmpty(&Each.Thumbprint)
			})

			|| Each.Linux.as_ref().is_some_and(|Each| NonEmpty(&Each.GPGKey))
	}) || Binary
		.Notarize
		.as_ref()
		.and_then(|Each| Each.MacOS.as_ref())
		.is_some_and(|Each| {
			NonEmpty(&Each.AppleID)

				|| NonEmpty(&Each.TeamID)

				|| NonEmpty(&Each.KeyPath)

				|| NonEmpty(&Each.KeyID)

				|| NonEmpty(&Each.Issuer)
		})

		|| Binary.Updater.as_ref().is_some_and(|Each| {
			Each.Enabled == Some(true) && NonEmpty(&Each.Pubkey)
		})
}

use std::{collections::HashMap, path::PathBuf};

use crate::Build::Driver::{
	Export::{
		Bundle::{
			Bundle_Path::Fn as Bundle_Path,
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
			Absent::Fn as Absent,
			Locked::Fn as Locked,
			Refresh_Derived::Fn as Refresh_Derived,
			Refresh_Store::Fn as Refresh_Store,
			Retry::Fn as Retry,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Fn as Distribution_Configured;
