//! # Build::Resolution::Host::Workbench_Route: The workbench-route resource folder for a manifest's binary name.

/// The workbench-route resource folder for a manifest's binary name.
pub fn Fn(BinaryName:&str) -> String {
	match BinaryName {
		"Mountain" => String::from("MountainRoute"),

		Other => Other.to_string(),
	}
}

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Resolution::Host::{
		Needed::Fn as Needed,
		Resolution::Struct as Resolution,
		Resolve::Fn as Resolve,
		Resource_Key::Fn as Resource_Key,
		Server_Entry::Fn as Server_Entry,
	},
};
use self::Fn as Workbench_Route;
