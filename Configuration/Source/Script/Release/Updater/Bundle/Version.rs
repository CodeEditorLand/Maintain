//! # Script::Release::Updater::Bundle::Version: The product version declared by the Tauri configuration.

/// The product version declared by the Tauri configuration.
pub(crate) fn Fn(Path:&Path) -> ErrorResultType<String> {

	let Handle = std::fs::File::open(Path).map_err(|Cause| {
		RuntimeErrorEnum::Refused(format!(
			"tauri configuration unreadable at {}: {Cause}",

			Path.display()
		))
	})?;

	let Value:serde_json::Value = serde_json::from_reader(
		std::io::BufReader::new(Handle),
	)
	.map_err(|Cause| {
		RuntimeErrorEnum::Refused(format!(
			"tauri configuration is not JSON at {}: {Cause}",

			Path.display()
		))
	})?;

	Hosted::JSON::Field::Str::Fn(&Value, "version")
		.map(|Each| Each.trim())
		.filter(|Each| !Each.is_empty())
		.map(|Each| Each.to_string())
		.ok_or_else(|| {
			RuntimeErrorEnum::Refused(format!(
				"tauri configuration has no version at {}",

				Path.display()
			))
		})
}

#[cfg(test)]
mod Tests {
	use super::Fn;

	#[test]
	fn reads_large_tauri_configuration_version_and_reports_errors() {
		let Root = std::env::temp_dir().join(format!(
			"land-updater-version-{}",

			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("temp root");

		let Config = Root.join("tauri.conf.json");

		let Padding = "x".repeat(200_000);

		let Text = format!("{{\"version\":\" 1.2.3 \",\"pad\":\"{Padding}\"}}");

		std::fs::write(&Config, Text).expect("config write");

		assert_eq!(Fn(&Config).ok().as_deref(), Some("1.2.3"));

		let Missing = Root.join("missing.json");

		assert!(Fn(&Missing).is_err());

		let Malformed = Root.join("malformed.json");

		std::fs::write(&Malformed, b"{not json").expect("malformed write");

		assert!(Fn(&Malformed).is_err());

		let No_Version = Root.join("no-version.json");

		std::fs::write(&No_Version, b"{\"productName\":\"Land\"}")
			.expect("no-version write");

		assert!(Fn(&No_Version).is_err());

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
