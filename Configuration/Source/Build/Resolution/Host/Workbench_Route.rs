//! # Build::Resolution::Host::Workbench_Route: The workbench-route resource folder for a manifest's binary name.

use bbtree::unsync::BBTreeMap;
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Workbench_Route;
use crate::Build::Resolution::Host::Resolution::Struct as Resolution;
use crate::Build::Resolution::Host::Resource_Key::Fn as Resource_Key;
use crate::Build::Resolution::Host::Resolve::Fn as Resolve;
use crate::Build::Resolution::Host::Server_Entry::Fn as Server_Entry;
use crate::Build::Resolution::Host::Needed::Fn as Needed;

/// The workbench-route resource folder for a manifest's binary name.
pub fn Fn(BinaryName:&str) -> String {
	match BinaryName {
		"Mountain" => String::from("MountainRoute"),

		Other => Other.to_string(),
	}
}
