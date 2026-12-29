//! # Build::Driver::CLI::Size::Size: Print the part sizes of the built product (one `size` receipt per build).

/// The built-product package parts owned by the build size receipt.
pub(crate) fn Parts(Root:&std::path::Path) -> Vec<(&'static str, PathBuf)> {
	let Rest_Tree = Root.join("Element/Rest/Target/Microsoft/VSCode");

	let mut Parts:Vec<(&'static str, PathBuf)> = vec![
		("rest/out", Rest_Tree.join("out")),
		("rest/extensions", Rest_Tree.join("extensions")),
		("rest/node_modules", Rest_Tree.join("node_modules")),
	];

	// The bundle layout follows the host Tauri builds for: a `.app` on macOS,
	// an installer directory on Windows and Linux. A macOS-only path reports
	// nothing on the other hosts.
	let Bundles:&[&str] = match std::env::consts::OS {
		"macos" => &["bundle/macos/Mountain.app"],

		"windows" => &["bundle/nsis", "bundle/msi"],

		_ => &["bundle/deb", "bundle/rpm", "bundle/appimage"],
	};

	for Tier in ["debug", "release"] {
		let Base = Root
			.join(Common::Profile::Layout::Build::TargetDirectory::Const)
			.join(Tier);

		let Some(Bundle) = Bundles
			.iter()
			.map(|Relative| Base.join(*Relative))
			.find(|Each| Each.is_dir())
		else {
			continue;
		};

		Parts.push(("app", Bundle.clone()));

		match std::env::consts::OS {
			"macos" => {
				Parts.push((
					"app/shell",
					Bundle.join("Contents/MacOS/Mountain"),
				));

				Parts.push(("app/node", Bundle.join("Contents/MacOS/node")));

				Parts
					.push(("app/resources", Bundle.join("Contents/Resources")));
			},

			"windows" => {
				Parts.push((
					"app/shell",
					Base.join(format!(
						"Mountain{}",
						std::env::consts::EXE_SUFFIX
					)),
				));
			},

			_ => {
				Parts.push(("app/shell", Base.join("Mountain")));
			},
		}

		break;
	}

	Parts
}

/// Print the part sizes of the built product (one `size` receipt per build).
pub(crate) fn Fn(Profile:&str, Environment:&HashMap<String, String>) {
	let Ok(Root) = std::env::current_dir() else {
		return;
	};

	let Product = Environment.get("Product").cloned().unwrap_or_default();

	println!("\nsize	{Profile}	product={Product}");

	for (Name, At) in Parts(&Root) {
		if let Ok(Bytes) = Dir_Bytes(&At) {
			println!("	{Name}	{:.1} MB", Bytes as f64 / 1_048_576.0);
		}
	}
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Build::Driver::CLI::{
		Compile::{
			Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources,
			Compile_Cocoon::Fn as Compile_Cocoon,
			Compile_Wind::Fn as Compile_Wind,
			Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest,
			Wind_IPC_Digest::Fn as Wind_IPC_Digest,
		},
		Environment::{
			Featureless_Defaults::Fn as Featureless_Defaults,
			Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend,
			Publish_Environment::Fn as Publish_Environment,
			Relevant::Fn as Relevant,
			Web::Fn as Web,
		},
		Producer::Rest_Producer::Struct as Rest_Producer,
		Resolve::{
			Build::Fn as Build,
			Dispatch::Fn as Dispatch,
			Route_Profiles::Fn as Route_Profiles,
			Route_Show::Fn as Route_Show,
			VariantBuild::Fn as VariantBuild,
		},
		Size::Dir_Bytes::Fn as Dir_Bytes,
		Stage::{
			Execute::Fn as Execute,
			Prepare::Fn as Prepare,
			Server::Fn as Server,
			Stage_Sidecar::Fn as Stage_Sidecar,
			TauriConfigOverride::Fn as TauriConfigOverride,
		},
	},
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
};
use ::Runtime::Command::Stream;
use self::Fn as Size;
