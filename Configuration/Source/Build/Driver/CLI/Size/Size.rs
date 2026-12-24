//! # Build::Driver::CLI::Size::Size: Print the part sizes of the built product (one `size` receipt per build).

use std::{collections::HashMap, path::PathBuf};
use colored::Colorize;
use crate::{
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};

use self::Fn as Size;
use crate::Build::Driver::CLI::Resolve::VariantBuild::Fn as VariantBuild;
use crate::Build::Driver::CLI::Resolve::Dispatch::Fn as Dispatch;
use crate::Build::Driver::CLI::Resolve::Build::Fn as Build;
use crate::Build::Driver::CLI::Size::Dir_Bytes::Fn as Dir_Bytes;
use crate::Build::Driver::CLI::Environment::Relevant::Fn as Relevant;
use crate::Build::Driver::CLI::Environment::Featureless_Defaults::Fn as Featureless_Defaults;
use crate::Build::Driver::CLI::Environment::Publish_Environment::Fn as Publish_Environment;
use crate::Build::Driver::CLI::Environment::Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend;
use crate::Build::Driver::CLI::Environment::Web::Fn as Web;
use crate::Build::Driver::CLI::Stage::Server::Fn as Server;
use crate::Build::Driver::CLI::Stage::Prepare::Fn as Prepare;
use crate::Build::Driver::CLI::Compile::Compile_Cocoon::Fn as Compile_Cocoon;
use crate::Build::Driver::CLI::Compile::Compile_Wind::Fn as Compile_Wind;
use crate::Build::Driver::CLI::Compile::Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest;
use crate::Build::Driver::CLI::Compile::Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources;
use crate::Build::Driver::CLI::Compile::Wind_IPC_Digest::Fn as Wind_IPC_Digest;
use crate::Build::Driver::CLI::Producer::Rest_Producer::Struct as Rest_Producer;
use crate::Build::Driver::CLI::Stage::Execute::Fn as Execute;
use crate::Build::Driver::CLI::Stage::Stage_Sidecar::Fn as Stage_Sidecar;
use crate::Build::Driver::CLI::Stage::TauriConfigOverride::Fn as TauriConfigOverride;
use crate::Build::Driver::CLI::Resolve::Route_Profiles::Fn as Route_Profiles;
use crate::Build::Driver::CLI::Resolve::Route_Show::Fn as Route_Show;

/// Print the part sizes of the built product (one `size` receipt per build).
pub(crate) fn Fn(Profile:&str, Environment:&HashMap<String, String>) {
	let Ok(Root) = std::env::current_dir() else {
		return;
	};

	let Product = Environment.get("Product").cloned().unwrap_or_default();

	let Rest_Tree = Root.join("Element/Rest/Target/Microsoft/VSCode");

	let mut Parts:Vec<(&str, PathBuf)> = vec![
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
		let Base = Root.join("Target").join(Tier);

		let Bundle = Bundles
			.iter()
			.map(|Relative| Base.join(*Relative))
			.find(|Each| Each.is_dir());

		let Some(Bundle) = Bundle else {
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

	println!("\nsize	{Profile}	product={Product}");

	for (Name, At) in Parts {
		if let Ok(Bytes) = Dir_Bytes(&At) {
			println!("	{Name}	{:.1} MB", Bytes as f64 / 1_048_576.0);
		}
	}
}
