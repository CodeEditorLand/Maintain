//! # Test::Build::Verify::Support::LandRoot: LandRoot

pub(crate) fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

use std::{collections::HashMap, path::PathBuf};

use LibraryMaintain::Build::{
	Driver::Verify,
	Resolution::Route::{
		Output::Env_Pairs::Fn as Env_Pairs,
		Profile::For_Profile::Fn as For_Profile,
	},
};
