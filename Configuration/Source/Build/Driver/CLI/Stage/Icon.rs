//! # Build::Driver::CLI::Stage::Icon: render the build's icon variant before Tauri reads config

/// Generate the resolved variant's icon set under Mountain's build-owned
/// `Target/Icon/<key>` directory and return the ordered paths for Tauri.
pub(crate) fn Fn(
	LandRoot:&std::path::Path,

	Environment:&BBTreeMap<String, String>,
) -> ErrorResultType<Option<::Icon::Set::IconSet>> {

	let Variant =
		crate::Build::Resolution::Variant::Resolution::Environment::Fn(
			Environment,
		);

	let Prefix = format!("Target/Icon/{}", Variant.Key());

	let Output = LandRoot.join("Element").join("Mountain").join(&Prefix);

	let Report = ::Icon::Fn::Ensure(
		LandRoot,

		Variant,

		&Output,

		&Prefix,

		::Icon::Set::Mode::Write,
	)
	.map_err(|Cause| RuntimeErrorEnum::Refused(format!("icon: {Cause}")))?;

	// The workbench titlebar and the other product-logo consumers use the same
	// resolved variant icon Tauri's window, bundle and tray receive.
	let Workbench = ::Icon::Workbench::Publish(LandRoot, Variant)
		.map_err(|Cause| RuntimeErrorEnum::Refused(format!("icon: {Cause}")))?;

	println!(
		"Icon: {} ({}) -> {}",

		Variant.Label(),

		Variant.Key(),

		Output.display()
	);

	if !Workbench.is_empty() {
		println!("Icon: workbench overlay -> {} path(s)", Workbench.len());
	}

	Ok(Some(Report.Set))
}

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
