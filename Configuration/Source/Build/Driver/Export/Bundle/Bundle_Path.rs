//! # Build::Driver::Export::Bundle::Bundle_Path: the bundle path the `package` and `verify` hooks inspect: the server tree for the `web-browser` profile, the host's Mountain bundle otherwise

/// The bundle path the `package` and `verify` hooks inspect: the server tree
/// for the `web-browser` profile, the host's Mountain bundle otherwise.
pub(crate) fn Fn(Context: &Context) -> PathBuf {
	let Level = Tier(Context);

	match Context.Profile == "web-browser" {
		true => Context.Root.join("Element/Rest/Target/Microsoft/VSCode"),

		false => {
			// The bundle artefact is host-specific: macOS writes a `.app`,
			// Windows an NSIS/MSI installer directory and Linux a deb/rpm/
			// appimage directory. A macOS-only path would refuse every
			// package step on the other hosts.
			let Bundles: &[&str] = match std::env::consts::OS {
				"macos" => &["bundle/macos/Mountain.app"],

				"windows" => &["bundle/nsis", "bundle/msi"],

				_ => &["bundle/deb", "bundle/rpm", "bundle/appimage"],
			};

			// `Mountain` is a member of the Land Cargo workspace, so a
			// workspace `tauri build` writes the bundle under `Land/Target`;
			// a standalone crate build writes under `Element/Mountain/Target`.
			// The shared artefact locator prefers the workspace target and
			// falls back to the standalone one.
			let Relatives: Vec<String> =
				Bundles.iter().map(|Each| (*Each).to_string()).collect();

			crate::Build::Driver::Export::Bundle::Target_Artifact::Fn(
				&Context.Root,
				Level,
				&Relatives,
				|Each| Each.exists(),
			)
		},
	}
}

use std::path::PathBuf;

use crate::Build::Driver::Export::{
	Bundle::Tier::Fn as Tier,
	Contract::Context::ContractContextRowType as Context,
	Hook::Build::Fn as Build,
};
use self::Fn as Bundle_Path;
