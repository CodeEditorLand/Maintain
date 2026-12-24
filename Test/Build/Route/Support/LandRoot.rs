//! # Test::Build::Route::Support::LandRoot: LandRoot

pub(crate) fn Fn() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Build::Resolution::Route::{
	Overlay::{All_Overlays::Fn as All_Overlays, For_Overlay::Fn as For_Overlay},
	Output::Env_Pairs::Fn as Env_Pairs,
	Parse::Tables::Fn as Tables,
	Preset::{
		Preset_Wind_Route::Fn as Preset_Wind_Route,
		Route_Of::Fn as Route_Of,
		Shells::Fn as Shells,
	},
	Profile::{All_Profiles::Fn as All_Profiles, For_Profile::Fn as For_Profile},
};
