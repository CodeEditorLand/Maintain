//! # Build::Contract::Decision::Resolve: Resolve the central plan row for one profile and its Route row.

use std::collections::{BTreeMap, HashMap};
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Resolve;
use crate::Build::Contract::Decision::Struct as Struct;
use crate::Build::Contract::Decision::Env_Pairs::Fn as Env_Pairs;
use crate::Build::Contract::Decision::Summary::Fn as Summary;
use crate::Build::Contract::Decision::Normalize_Mode::Fn as Normalize_Mode;
use crate::Build::Contract::Decision::Normalize_Variant::Fn as Normalize_Variant;
use crate::Build::Contract::Decision::Variant_Plan::Fn as Variant_Plan;

/// Resolve the central plan row for one profile and its Route row.
///
/// # Errors
///
/// Returns `Enum::Refused` when `LandBundleMode` or `LandBundleVariant` names
/// an unknown value.
pub fn Fn(
	Profile:&str,

	Row:Option<&crate::Build::Resolution::Route::Table::Route_Row::Struct>,

	Environment:&HashMap<String, String>,
) -> Type<Struct> {
	let Lower = Profile.to_ascii_lowercase();

	let Row_Preset = Row.map(|Each| Each.Preset.clone()).unwrap_or_default();

	let Row_Variant = Row.map(|Each| Each.Variant.clone()).unwrap_or_default();

	let Row_LandRoute =
		Row.map(|Each| Each.LandRoute.clone()).unwrap_or_default();

	let Row_Boot = Row.map(|Each| Each.Boot).unwrap_or(false);

	let Route = match Row_Preset.is_empty() {
		true => Profile.to_string(),

		false => Row_Preset.clone(),
	};

	let NodeEnv = Environment.get("NODE_ENV").map(String::as_str).unwrap_or("");

	let Production =
		Lower.starts_with("production") || Lower.starts_with("release");

	let Release = Production || NodeEnv == "production";

	let Browser_Route = Row_Variant.to_ascii_lowercase().contains("browser")
		|| matches!(
			Row_Preset.as_str(),
			"ServerBrowser" | "WorkerBrowser" | "GroveWeb"
		)
		|| Lower.contains("browser")
		|| Lower == "web-browser"
		|| Lower.ends_with("-web");

	let Electron_Route = Row_Variant.eq_ignore_ascii_case("Electron")
		|| Row_Preset == "Electron"
		|| Lower.contains("electron");

	let Tauri_Route =
		matches!(
			Row_Preset.as_str(),
			"Bundled"
				| "Embedded"
				| "IPC"
				| "Minimal"
				| "Remote"
				| "Server"
				| "Sidecar"
				| "Sky"
				| "Static"
				| "Worker"
				| "Grove"
		) || matches!(Row_Variant.as_str(), "Mountain" | "Bundled/Workbench");

	let Default_Mode = match Production
		|| Lower.contains("bundled")
		|| (NodeEnv == "production" && Row_Boot)
	{
		true => "bundled",

		false => "modules",
	};

	let Mode = match Environment
		.get("LandBundleMode")
		.map(|Each| Each.trim())
		.filter(|Each| !Each.is_empty())
	{
		Some(Value) => Normalize_Mode(Value)?,

		None => Default_Mode.to_string(),
	};

	let Default_Variant = match () {
		_ if Lower.contains("sessions") => "sessions",

		_ if Browser_Route => "browser",

		_ if Electron_Route => "electron",

		_ if Lower.contains("workbench") => "workbench",

		_ if Tauri_Route => "electron",

		_ => "workbench",
	};

	let Variant = match Environment
		.get("LandBundleVariant")
		.map(|Each| Each.trim())
		.filter(|Each| !Each.is_empty())
	{
		Some(Value) => Normalize_Variant(Value)?,

		None => Default_Variant.to_string(),
	};

	let (Shims, Overlays) = Variant_Plan(&Variant);

	let Entry = String::from("workbench");

	let Base = format!("/RestBundle/{Variant}/");

	let Canonical = format!(
		"profile={Profile}\nroute={Route}\nlandRoute={Row_LandRoute}\n\
		 mode={Mode}\nvariant={Variant}\nentry={Entry}\nbase={Base}\n\
		 shims={}\noverlays={}\nrelease={Release}\n",
		Shims.join(","),
		Overlays.join(","),
	);

	let Digest = Projective::File::Digest_Of::Fn(&Canonical);

	let Slug = Spatial::Path::Slug::Fn(Profile, &['/', '\\', ':', ' ', '\t']);

	let BuildId = format!(
		"{}-{}",
		match Slug.is_empty() {
			true => "build",

			false => Slug.as_str(),
		},
		&Digest[..12]
	);

	Ok(Struct {
		Base,

		BuildId,

		Defines:BTreeMap::new(),

		Entry,

		Externals:Vec::new(),

		LandRoute:Row_LandRoute,

		Mode,

		Overlays,

		Profile:Profile.to_string(),

		Release,

		Route,

		Shims,

		Variant,
	})
}
