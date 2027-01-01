//! # Watch::Variant: the Sky shell variant the live loop builds

/// The Sky shell variant when neither the flag nor the environment names one:
/// the Tauri app.
const DEFAULT: &str = "Mountain";

/// The Sky shell variant: an explicit `--Variant`, then `Variant`, then
/// `Mountain`.
///
/// A blank flag or environment value is treated as absent, matching Rest's own
/// `Variant` environment resolution.
pub fn Fn(Flag: Option<String>, From_Env: Option<&str>) -> String {

	Flag.map(|Each| Each.trim().to_string())
		.filter(|Each| !Each.is_empty())
		.or_else(|| {
			From_Env
				.map(str::trim)
				.filter(|Each| !Each.is_empty())
				.map(str::to_string)
		})
		.unwrap_or_else(|| String::from(DEFAULT))
}
