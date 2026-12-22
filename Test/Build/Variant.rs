//! # LibraryMaintain::Test::Build::Variant: the shell/route mapping consumed by Maintain Pages and Build
//!
//! ## Contract
//!
//! - `Route_Of` and `Shells` read the reflected `routeShell.json` fact
//!   (`Element/Rest/Generated/Fact/routeShell.json`), matching Sky's
//!   `Source/Shell/RouteShell.ts` `ShellTable` for all ten shell names (Browser
//!   R1, BrowserProxy R8, Electron R7, Mountain R3, Node R33, Bundled/Browser
//!   R40, Bundled/Electron R7, Bundled/Sessions R40, Bundled/Workbench R30,
//!   Mountain/WebviewHost R35); the authored list is fallback only.
//! - `Canonical_Route` accepts Wind route ids `R1`..`R43` (case-insensitive)
//!   and the twelve presets, and returns `None` for `R0`, `R44`, `R`, and
//!   non-preset names.
//! - `Route_Env` maps a Wind route id or preset to `LandRoute=<record>`, a
//!   shell name to `LandRoute=<Route_Of(Shell)>` + `Variant=<canonical>`, empty
//!   to no env, and refuses anything else naming the known shells, routes and
//!   presets.
//! - `Apply_Shell` writes `Variant`, `LandRoute`, `Pack`, `Boot` and the
//!   workbench flag for a shell (Bundled/Workbench -> Pack `workbench`, Boot
//!   `true`, LandRoute `R30`).
//! - `MUST` fail on any violation; no silent skip.
//!
//! ## Limits
//!
//! - Does not run `Pages`/`astro build`; it pins the resolution and env the
//!   build consumes.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use bbtree::unsync::BBTreeMap;
use LibraryMaintain::{
	Build::Variant::{
		Apply_Shell,
		Canonical_Route,
		Route_Env,
		Route_Of,
		Shells,
	},
	Runtime::Error::Enum,
};

#[test]
fn RouteTableMatchesSkyShellTable() {
	let Expected = [
		("Browser", "R1"),
		("BrowserProxy", "R8"),
		("Electron", "R7"),
		("Mountain", "R3"),
		("Node", "R33"),
		("Bundled/Browser", "R40"),
		("Bundled/Electron", "R7"),
		("Bundled/Sessions", "R40"),
		("Bundled/Workbench", "R30"),
		("Mountain/WebviewHost", "R35"),
	];

	assert_eq!(Shells().len(), Expected.len(), "ten shells are mapped");

	for (Shell, Route) in Expected {
		assert!(
			Shells().iter().any(|Each| Each == Shell),

			"shell {Shell} is declared in Shells"
		);

		assert_eq!(Route_Of(Shell), Route, "shell {Shell} maps to {Route}");
	}
}

#[test]
fn CanonicalRouteAcceptsIDsAndPresets() {

	assert_eq!(Canonical_Route("R30").as_deref(), Some("R30"));

	assert_eq!(Canonical_Route("r5").as_deref(), Some("R5"));

	assert_eq!(Canonical_Route("R1").as_deref(), Some("R1"));

	assert_eq!(Canonical_Route("R43").as_deref(), Some("R43"));

	assert_eq!(Canonical_Route("sidecar").as_deref(), Some("Sidecar"));

	assert_eq!(Canonical_Route("Offline").as_deref(), Some("Offline"));

	assert_eq!(Canonical_Route("R0"), None);

	assert_eq!(Canonical_Route("R44"), None);

	assert_eq!(Canonical_Route("R"), None);

	assert_eq!(Canonical_Route("Nope"), None);
}

#[test]
fn RouteEnvAcceptsRouteIDsAndPresets() {

	assert_eq!(
		Route_Env("R30").expect("R30 resolves"),

		vec![("LandRoute", "R30".to_string())]
	);

	assert_eq!(
		Route_Env("r5").expect("r5 resolves"),

		vec![("LandRoute", "R5".to_string())]
	);

	assert_eq!(
		Route_Env("sidecar").expect("sidecar resolves"),

		vec![("LandRoute", "Sidecar".to_string())]
	);

	assert!(Route_Env("").expect("empty resolves").is_empty());

	assert!(Route_Env("   ").expect("blank resolves").is_empty());
}

#[test]
fn RouteEnvMapsShellsToLandRouteAndCanonicalVariant() {

	assert_eq!(
		Route_Env("mountain").expect("mountain resolves"),

		vec![
			("LandRoute", "R3".to_string()),

			("Variant", "Mountain".to_string()),
		]
	);

	assert_eq!(
		Route_Env("Bundled/Workbench").expect("bundled resolves"),

		vec![
			("LandRoute", "R30".to_string()),

			("Variant", "Bundled/Workbench".to_string()),
		]
	);

	assert_eq!(
		Route_Env("browser").expect("browser resolves"),

		vec![
			("LandRoute", "R1".to_string()),

			("Variant", "Browser".to_string()),
		]
	);
}

#[test]
fn RouteEnvRefusesUnknownNamingKnown() {

	match Route_Env("Nope").expect_err("unknown is refused") {
		Enum::Refused(Message) => {
			assert!(
				Message.contains("Unknown Variant 'Nope'"),

				"names the refused value: {Message}"
			);

			assert!(
				Message.contains("routes: R1-R43"),

				"names the route range: {Message}"
			);

			assert!(
				Message.contains("presets: Server"),

				"names the presets: {Message}"
			);
		},

		Other => panic!("expected Refused, got {Other}"),
	}
}

#[test]
fn ApplyShellCarriesLandRoute() {

	let mut Mountain = BBTreeMap::new();

	Apply_Shell("Mountain", &mut Mountain);

	assert_eq!(Mountain.get("Variant").map(String::as_str), Some("Mountain"));

	assert_eq!(Mountain.get("LandRoute").map(String::as_str), Some("R3"));

	assert_eq!(Mountain.get("Pack").map(String::as_str), Some(""));

	assert_eq!(Mountain.get("Boot").map(String::as_str), Some("false"));

	assert_eq!(Mountain.get("Mountain").map(String::as_str), Some("true"));

	let mut Bundled = BBTreeMap::new();

	Apply_Shell("Bundled/Workbench", &mut Bundled);

	assert_eq!(Bundled.get("LandRoute").map(String::as_str), Some("R30"));

	assert_eq!(Bundled.get("Pack").map(String::as_str), Some("workbench"));

	assert_eq!(Bundled.get("Boot").map(String::as_str), Some("true"));

	assert_eq!(Bundled.get("Mountain").map(String::as_str), Some("true"));

	let mut Node = BBTreeMap::new();

	Apply_Shell("Node", &mut Node);

	assert_eq!(Node.get("LandRoute").map(String::as_str), Some("R33"));

	assert_eq!(Node.get("Browser").map(String::as_str), Some("true"));
}
