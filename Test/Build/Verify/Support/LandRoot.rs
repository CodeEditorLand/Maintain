//! # Test::Build::Verify::Support::LandRoot: LandRoot

pub(crate) fn Fn() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

use std::{collections::HashMap, path::PathBuf};

use LibraryMaintain::Build::{
	Driver::Verify,
	Resolution::Route::{
		Output::Environment_Pairs::Fn as Environment_Pairs,
		Profile::For_Profile::Fn as For_Profile,
	},
};
