//! # Build::Driver::CLI::Stage::Icon: render the build's icon variant before Tauri reads config

/// Generate the resolved variant's icon set under Mountain's build-owned
/// `Target/Icon/<key>` directory and return the ordered paths for Tauri.
pub(crate) fn Fn(
	LandRoot:&std::path::Path,

	Environment:&std::collections::HashMap<String, String>,
) -> Type<Option<crate::Icon::Set::Struct>> {

	let Variant = match Environment.get("IconVariant") {
		Some(_) => crate::Icon::Variant::Enum::Of_Environment(Environment),

		None => {
			Environment
				.get("LandBundleProfile")
				.and_then(|Name| crate::Icon::Variant::Enum::Of_Profile(Name))
				.unwrap_or_else(|| {
					crate::Icon::Variant::Enum::Of_Environment(Environment)
				})
		},
	};

	let Prefix = format!("Target/Icon/{}", Variant.Key());

	let Output = LandRoot.join("Element").join("Mountain").join(&Prefix);

	let Report = crate::Icon::Fn::Ensure(
		LandRoot,

		Variant,

		&Output,

		&Prefix,

		crate::Icon::Set::Mode::Write,
	)
	.map_err(|Cause| Enum::Refused(format!("icon: {Cause}")))?;

	// The workbench titlebar and the other product-logo consumers use the same
	// resolved variant icon Tauri's window, bundle and tray receive.
	let Workbench = crate::Icon::Workbench::Publish(LandRoot, Variant)
		.map_err(|Cause| Enum::Refused(format!("icon: {Cause}")))?;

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

use crate::Runtime::Error::{Enum, Result::Type};
