//! # Build::Driver::CLI::Stage::Tauri_Command: one policy for Tauri CLI command lines

/// Whether `Command` is a `pnpm tauri <Verb>` invocation.
pub(crate) fn Is(Command:&[String], Verb:&str) -> bool {

	Command.first().map(String::as_str) == Some("pnpm")

		&& Command.get(1).map(String::as_str) == Some("tauri")

		&& Command.get(2).map(String::as_str) == Some(Verb)
}

/// Forward the resolved `CargoFeatures` list to a `pnpm tauri <Verb>` command.
///
/// Tauri reads `--features` from the command line, not the `CargoFeatures`
/// environment variable. The list is trimmed, ignored when empty, and never
/// appended when the caller already supplied `--features` or `-f`. Returns the
/// forwarded feature list when a pair was appended, otherwise `None`.
pub(crate) fn Forward_Cargo_Features(
	Command:&mut Vec<String>,

	Verb:&str,

	Features:Option<&str>,
) -> Option<String> {

	if !Is(Command, Verb) {
		return None;
	}

	let Features = Features?.trim();

	if Features.is_empty() {
		return None;
	}

	if Command.iter().any(|Item| Item == "--features" || Item == "-f") {
		return None;
	}

	Command.push("--features".to_string());

	Command.push(Features.to_string());

	Some(Features.to_string())
}

#[cfg(test)]
mod Tests {
	use super::{Forward_Cargo_Features, Is};

	fn Command(Items:&[&str]) -> Vec<String> {
		Items.iter().map(|Each| (*Each).to_string()).collect()
	}

	#[test]
	fn Only_The_Matching_Tauri_Verb_Receives_Features() {
		let mut Build = Command(&["pnpm", "tauri", "build"]);

		assert_eq!(
			Some("RouteWindow,DevLog".to_string()),

			Forward_Cargo_Features(
				&mut Build,

				"build",

				Some(" RouteWindow,DevLog ")
			)
		);

		assert_eq!(
			Command(&[
				"pnpm",

				"tauri",

				"build",

				"--features",

				"RouteWindow,DevLog"
			]),

			Build
		);

		let mut Dev = Command(&["pnpm", "tauri", "dev"]);

		assert_eq!(
			None,

			Forward_Cargo_Features(&mut Dev, "build", Some("DevLog"))
		);

		assert!(Is(&Dev, "dev"));
	}

	#[test]
	fn Caller_Features_And_Empty_Lists_Are_Left_Alone() {
		let mut Explicit = Command(&["pnpm", "tauri", "dev", "-f", "Custom"]);

		assert_eq!(
			None,

			Forward_Cargo_Features(&mut Explicit, "dev", Some("DevLog"))
		);

		assert_eq!(
			Command(&["pnpm", "tauri", "dev", "-f", "Custom"]),

			Explicit
		);

		let mut Blank = Command(&["pnpm", "tauri", "dev"]);

		assert_eq!(
			None,

			Forward_Cargo_Features(&mut Blank, "dev", Some("   "))
		);

		assert_eq!(Command(&["pnpm", "tauri", "dev"]), Blank);
	}
}
