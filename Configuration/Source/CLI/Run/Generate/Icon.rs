//! # CLI::Run::Generate::Icon: generate one app icon set from the one SVG

/// Generate or check one icon variant set.
pub fn Fn(
	Variant:Option<String>,

	Flavor:Option<String>,

	Profile:Option<String>,

	Output:Option<std::path::PathBuf>,

	DryRun:bool,

	Check:bool,
) -> ErrorResultType<()> {

	let LandRoot = Root::Fn::Fn()?;

	// A generated route profile names its own icon in the descriptor, so
	// `Maintain Icon --Profile <name>` selects that profile's variant instead
	// of silently writing the tracked default set. An explicit Variant/Flavor
	// with a custom profile keeps the flavour-overlay fallback.
	let ProfileIcon = Profile
		.as_deref()
		.and_then(crate::Build::Resolution::Profile_Descriptor::Icon_Of_Profile)
		.and_then(::Icon::Variant::IconVariant::From_Key);

	let Selected =
		(Variant.is_some() || Flavor.is_some()) || ProfileIcon.is_some();

	let IconVariant = if Selected {
		let Resolution =
			crate::Build::Resolution::Variant::Resolution::Resolve::Fn(
				&LandRoot,

				Variant.as_deref(),

				Flavor.as_deref(),

				Profile.as_deref(),
			)?;

		// Read the resolved identity the build driver reads, so the CLI and a
		// build of the same profile can never pick different icon variants.
		Resolution
			.Environment
			.get("IconVariant")
			.and_then(|Key| ::Icon::Variant::IconVariant::From_Key(Key))
			.unwrap_or_else(|| {
				::Icon::Variant::IconVariant::Of_Flavors(&Resolution.Flavor)
			})
	} else {
		::Icon::Variant::IconVariant::Default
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
		::Icon::Set::Mode::Check
	} else if DryRun {
		::Icon::Set::Mode::DryRun
	} else {
		::Icon::Set::Mode::Write
	};

	let Report = ::Icon::Fn::Ensure(&LandRoot, IconVariant, &Output, "", Mode)
		.map_err(RuntimeErrorEnum::Refused)?;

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
		::Icon::Set::Mode::DryRun => {
			println!(
				"icon: dry run, {} file(s) would be generated",

				Report.Set.Files.len()
			);
		},

		::Icon::Set::Mode::Check => {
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

		::Icon::Set::Mode::Write => {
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
	if Selected && Mode == ::Icon::Set::Mode::Write {
		let Workbench = ::Icon::Workbench::Publish(&LandRoot, IconVariant)
			.map_err(RuntimeErrorEnum::Refused)?;

		if !Workbench.is_empty() {
			println!("icon: workbench overlay -> {} path(s)", Workbench.len());
		}
	}

	Ok(())
}

use ::Generator::Runtime::Error::{RuntimeErrorEnum, Result::ErrorResultType};

use ::Runtime::Root;
