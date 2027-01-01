//! # Build::Resolution::Host::Workbench_Route: The workbench-route resource folder for a manifest's binary name.

/// The workbench-route resource folder for a manifest's binary name.
pub fn Fn(BinaryName:&str) -> String {

	match BinaryName {
		"Mountain" => String::from("MountainRoute"),

		Other => Other.to_string(),
	}
}

use crate::Build::Resolution::Host::{
	Resolution::HostResolution as Resolution,
};

use self::Fn as Workbench_Route;
