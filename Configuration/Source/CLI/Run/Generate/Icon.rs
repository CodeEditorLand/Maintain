//! # CLI::Run::Generate::Icon: generate one app icon set from the one SVG

/// Generate or check one icon variant set.
pub fn Fn(
	Variant:Option<String>,

	Flavor:Option<String>,

	Profile:Option<String>,

	Output:Option<std::path::PathBuf>,

	DryRun:bool,

	Check:bool,
) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Selected = Variant.is_some() || Flavor.is_some();

	let IconVariant = if Selected {
		let Resolution =
			crate::Build::Resolution::Variant::Resolution::Resolve::Fn(
				&LandRoot,
				Variant.as_deref(),
				Flavor.as_deref(),
				Profile.as_deref(),
			)?;

		crate::Icon::Variant::Enum::Of_Flavors(&Resolution.Flavor)
	} else {
		crate::Icon::Variant::Enum::Default
	};

	let Output = match Output {
		Some(Path) => Path,

		None if Selected => {
			LandRoot
				.join("Element")
				.join("Mountain")
				.join("Target")
				.join("Icon")
				.join(IconVariant.Key())
		},

		None => LandRoot.join("Element").join("Mountain").join("icons"),
	};

	let Mode = if Check {
		crate::Icon::Set::Mode::Check
	} else if DryRun {
		crate::Icon::Set::Mode::DryRun
	} else {
		crate::Icon::Set::Mode::Write
	};

	let Report =
		crate::Icon::Fn::Ensure(&LandRoot, IconVariant, &Output, "", Mode)
			.map_err(Enum::Refused)?;

	println!(
		"icon: {} ({}) -> {}",
		IconVariant.Label(),
		IconVariant.Key(),
		Output.display()
	);

	for File in &Report.Set.Files {
		println!("  {File}");
	}

	match Mode {
		crate::Icon::Set::Mode::DryRun => {
			println!(
				"icon: dry run, {} file(s) would be generated",
				Report.Set.Files.len()
			);
		},

		crate::Icon::Set::Mode::Check => {
			if !Report.Changed.is_empty() {
				eprintln!(
					"icon: {} file(s) differ from the rendered source: {}",
					Report.Changed.len(),
					Report.Changed.join(", ")
				);

				std::process::exit(1);
			}

			println!("icon: up to date");
		},

		crate::Icon::Set::Mode::Write => {
			if Report.Changed.is_empty() {
				println!("icon: up to date");
			} else {
				println!(
					"icon: wrote {} file(s): {}",
					Report.Changed.len(),
					Report.Changed.join(", ")
				);
			}
		},
	}

	// An explicit variant selection also publishes the workbench overlay, so
	// `Maintain Icon --Flavor <variant>` refreshes the same titlebar/product
	// icon the build's Tauri set uses. A bare `Maintain Icon` keeps writing the
	// tracked default set only.
	if Selected && Mode == crate::Icon::Set::Mode::Write {
		let Workbench = crate::Icon::Workbench::Publish(&LandRoot, IconVariant)
			.map_err(Enum::Refused)?;

		if !Workbench.is_empty() {
			println!("icon: workbench overlay -> {} path(s)", Workbench.len());
		}
	}

	Ok(())
}

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Root,
};
