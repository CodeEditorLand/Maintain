//! # Build::Driver::Export::Pipeline::Handler_For: Resolve one export hook to its handler, or `None` when the hook is not one

/// Resolve one export hook to its handler, or `None` when the hook is not one
/// of the eight non-retire hooks owned by
/// `Store::Workflow::Procedure::Export_Handlers::Const` (the single hook-name
/// owner shared with `Build::Coordinator::Stage_Kind::From_Hook`).
pub fn Fn(Hook:&str) -> Option<Handler<Context>> {
	if !Store::Workflow::Procedure::Export_Handlers::Const.contains(&Hook) {
		return None;
	}

	match Hook {
		crate::Build::Order::Stage_Resolve => Some(Resolve as Handler<Context>),

		crate::Build::Order::Stage_Derive => Some(Derive as Handler<Context>),

		crate::Build::Order::Stage_Compile => Some(Compile as Handler<Context>),

		crate::Build::Order::Stage_Stage => Some(Stage as Handler<Context>),

		crate::Build::Order::Stage_Build => Some(Build as Handler<Context>),

		crate::Build::Order::Stage_Package => Some(Package as Handler<Context>),

		crate::Build::Order::Stage_Verify => Some(Verify as Handler<Context>),

		crate::Build::Order::Stage_Settle => Some(Settle as Handler<Context>),

		_ => None,
	}
}

use std::path::PathBuf;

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
		Pipeline::Run::Fn as Run,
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
use self::Fn as Handler_For;
