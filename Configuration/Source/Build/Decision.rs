//! # Build::Decision: the one plan row a build runs
//!
//! ## Contract
//!
//! - `Struct`: the resolved plan row: `Profile`, `Route`, `LandRoute`, `Mode`,
//!   `Variant`, `Entry`, `Base`, `Shims`, `Overlays`, `BuildId`, `Release`,
//!   `Defines` and `Externals`.
//! - `Resolve(Profile, Row, Environment) -> Type<Struct>`: resolves the profile
//!   and Route row into the one plan row. `production`/`release` profiles and
//!   `*bundled*` profiles (plus a production `NODE_ENV` on a bundled Route row)
//!   resolve to `mode=bundled`; debug profiles without a bundled Route resolve
//!   to `mode=modules`. A Tauri route resolves to `variant=electron`, a browser
//!   route to `variant=browser`, sessions profiles to `variant=sessions`, and
//!   workbench profiles to `variant=workbench`; the entry is always the logical
//!   `workbench`.
//! - `MUST` accept `LandBundleMode` (`bundled` or `modules`) and
//!   `LandBundleVariant` (`electron`, `browser`, `workbench` or `sessions`) as
//!   explicit overrides and refuse any other value (mechanism: `Normalize_*`).
//! - `MUST` derive `Base` as `/RestBundle/<variant>/` and `BuildId` from the
//!   plan fields (mechanism: `Base`, `Digest`).
//! - `Env_Pairs(&Struct)` returns the `LandBundle*` environment pairs the rest
//!   of the build reads; `MUST` not infer them again from `Pack`/`Boot`.
//!
//! ## Limits
//!
//! - Does not read the Route record or profile file itself; `Build::CLI`
//!   supplies the profile name and the resolved Route row.
//! - Does not compute `sourceDigest` or `cacheKey`; `Build::Bundle` owns those
//!   against the compiled Rest tree and request.
//! - Does not read `Pack`/`Boot` from the environment; those legacy values stay
//!   for diagnostics and old Sky compatibility only.
//!
//! Because: the Rest–Sky bundle protocol has one decision table and `Sky` MUST
//! NOT infer the workbench variant from `Pack`, `Boot` or `Bundle` flags; one
//! resolver keeps the request, the manifest handoff and the Sky page in
//! agreement.

use std::collections::{BTreeMap, HashMap};

use crate::Runtime::Error::{Enum, Result::Type};

/// The one resolved plan row a build runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The resolved profile name.
	pub Profile:String,

	/// The Route record's route/preset name (`Bundled`, `Sidecar`, ...).
	pub Route:String,

	/// The Wind route id (`R1`..`R43`).
	pub LandRoute:String,

	/// `bundled` or `modules`.
	pub Mode:String,

	/// `electron`, `browser`, `workbench` or `sessions`.
	pub Variant:String,

	/// The logical Rest entry name (`workbench`).
	pub Entry:String,

	/// The URL base the Sky page and manifest use (`/RestBundle/<variant>/`).
	pub Base:String,

	/// The Rest shim names for the variant, in application order.
	pub Shims:Vec<String>,

	/// The Sky overlay names for the variant, in application order.
	pub Overlays:Vec<String>,

	/// The deterministic plan build id (`<profile>-<digest12>`).
	pub BuildId:String,

	/// Whether this profile is a production/release build.
	pub Release:bool,

	/// Build defines carried by the request.
	pub Defines:BTreeMap<String, String>,

	/// Module specifiers the bundle deliberately leaves external.
	pub Externals:Vec<String>,
}

/// Resolve the central plan row for one profile and its Route row.
///
/// # Errors
///
/// Returns `Enum::Refused` when `LandBundleMode` or `LandBundleVariant` names
/// an unknown value.
pub fn Resolve(
	Profile:&str,

	Row:Option<&crate::Build::Route::Route_Row>,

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

	let Digest = Projective::File::Digest_Of(&Canonical);

	let Slug = Spatial::Path::Slug(Profile, &['/', '\\', ':', ' ', '\t']);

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

/// The `LandBundle*` environment pairs for a resolved plan row.
pub fn Env_Pairs(Plan:&Struct) -> Vec<(&'static str, String)> {
	vec![
		("LandBundleMode", Plan.Mode.clone()),
		("LandBundleVariant", Plan.Variant.clone()),
		("LandBundleEntry", Plan.Entry.clone()),
		("LandBundleBase", Plan.Base.clone()),
		("LandBundleBuildId", Plan.BuildId.clone()),
		("LandBundleProfile", Plan.Profile.clone()),
		("LandBundleRoute", Plan.Route.clone()),
		(
			"LandBundleRelease",
			match Plan.Release {
				true => "true".to_string(),

				false => "false".to_string(),
			},
		),
		("LandBundleShims", Plan.Shims.join(" ")),
		("LandBundleOverlays", Plan.Overlays.join(" ")),
	]
}

/// One-line plan summary for build output.
pub fn Summary(Plan:&Struct) -> String {
	format!(
		"profile={} route={} mode={} variant={} entry={} base={} buildId={} release={}",
		Plan.Profile,
		Plan.Route,
		Plan.Mode,
		Plan.Variant,
		Plan.Entry,
		Plan.Base,
		Plan.BuildId,
		Plan.Release
	)
}

/// Validate and normalise an explicit `LandBundleMode` override.
fn Normalize_Mode(Value:&str) -> Type<String> {
	match Value.to_ascii_lowercase().as_str() {
		"bundled" => Ok(String::from("bundled")),

		"modules" => Ok(String::from("modules")),

		Other => {
			Err(Enum::Refused(format!(
				"LandBundleMode `{Other}` is not `bundled` or `modules`"
			)))
		},
	}
}

/// Validate and normalise an explicit `LandBundleVariant` override.
fn Normalize_Variant(Value:&str) -> Type<String> {
	match Value.to_ascii_lowercase().as_str() {
		"electron" => Ok(String::from("electron")),

		"browser" => Ok(String::from("browser")),

		"workbench" => Ok(String::from("workbench")),

		"sessions" => Ok(String::from("sessions")),

		Other => {
			Err(Enum::Refused(format!(
				"LandBundleVariant `{Other}` is not `electron`, `browser`, \
			 `workbench` or `sessions`"
			)))
		},
	}
}

/// The Rest shims and Sky overlays for one variant, in application order.
fn Variant_Plan(Variant:&str) -> (Vec<String>, Vec<String>) {
	let Shims:&[&str] = match Variant {
		"electron" => &["rest-payload", "electron-ipc"],

		_ => &["rest-payload"],
	};

	let Overlays:&[&str] = match Variant {
		"electron" => {
			&[
				"nls",
				"telemetry",
				"phase-advance",
				"wind-preload",
				"electron-bootstrap",
				"skybridge",
				"workers",
			]
		},

		_ => &["nls", "telemetry", "workers"],
	};

	(
		Shims.iter().map(|Each| (*Each).to_string()).collect(),
		Overlays.iter().map(|Each| (*Each).to_string()).collect(),
	)
}
