//! # Build::Package::Tests::Support::Source::Tauri_Node_Facts: the fixed Tauri Node facts fixture

/// The fixed Tauri Node facts fixture.
pub(crate) fn Fn() -> Node_Facts {
	Node_Facts {
		Name: String::from("node.exe"),

		Source: String::from(
			"Element/SideCar/x86_64-pc-windows-msvc/NODE/24/node.exe",
		),

		Source_Version_Directory: String::from(
			"Element/SideCar/x86_64-pc-windows-msvc/NODE/24",
		),

		Version: String::from("v24.24.0"),
	}
}

use crate::Build::Package::Schema::Node_Facts;
