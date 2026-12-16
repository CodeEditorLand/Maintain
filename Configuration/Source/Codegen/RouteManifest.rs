//! # Codegen::RouteManifest: emit the three-tier route manifest
//!
//! ## What this is
//!
//! The route pass: scan the three routing sources, group the names by the
//! tier that owns them, and write the TypeScript manifest and the coverage
//! report from one list of `Route` values.
//!
//! ## Why it exists
//!
//! The runtime router asks one question of three sources: does Mountain's
//! Rust handler know this method, does a stock VS Code lift know it, or does
//! a hand-rolled Cocoon fallback know it. The shell answered that by
//! grepping three trees into three temporary files and pasting the sets into
//! a TypeScript module. This pass scans the same three sources, groups the
//! names by the tier that owns them, and emits the manifest and the coverage
//! report from one list of `Route` values.
//!
//! ## What it refuses
//!
//! - A fourth tier: tier four is the absence of all three, so it is computed by
//!   the router and never written here.
//! - A name table: the three sets are grouped from one scan, so a name cannot
//!   appear in a tier its source did not name.
//! - A write in a dry run: the flag prints the two artefacts and touches
//!   nothing.
//!
//! Implementation detail: `Scan`, `MountainRoutes`, `StockRoutes`,
//! `FallbackRoutes`, `Names`, `Set`, `RenderManifest`, `RenderReport`,
//! `PushList`, `Compile`, `Relative`, `Differs` and `Write` are used by `Fn`
//! alone.

use std::{
	collections::BTreeSet,
	fs,
	path::{Path, PathBuf},
};

use regex::Regex;

use crate::{
	Codegen::{Emit, Route},
	Runtime::{
		Error::{Enum, Result::Type},
		Walk::Entry::Struct as Entry,
	},
};
use super::Show;

/// The directory Mountain's request arms live in.
const Mountain:&str =
	"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest";

/// The one file the stock lifts live in.
const StockLift:&str =
	"Element/Cocoon/Source/Services/Handler/VSCodeAPI/StockLift.ts";

/// The directory the bespoke fallbacks live in.
const Fallback:&str = "Element/Cocoon/Source/Services/Handler/VSCodeAPI";

/// The generated manifest.
const Manifest:&str = "Element/Cocoon/Source/Generated/RouteManifest.ts";

/// The generated coverage report.
const Report:&str = "Element/Cocoon/Source/Generated/RouteManifest.Report.md";

/// Emit the route manifest and its coverage report.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Routes = Scan(LandRoot)?;

	let ManifestText = RenderManifest(&Routes);

	let ReportText = RenderReport(&Routes);

	let ManifestAt = LandRoot.join(Manifest);

	let ReportAt = LandRoot.join(Report);

	let ManifestEmit = Emit::Struct {
		Path:ManifestAt.clone(),

		Changed:Differs(&ManifestAt, ManifestText.as_bytes())?,
	};

	let ReportEmit = Emit::Struct {
		Path:ReportAt.clone(),

		Changed:Differs(&ReportAt, ReportText.as_bytes())?,
	};

	match DryRun {
		true => {},

		false => {
			Write(&ManifestAt, &ManifestText)?;

			Write(&ReportAt, &ReportText)?;
		},
	}

	let ManifestChanged = Show::Fn("route-manifest", &[ManifestEmit]);

	let ReportChanged = Show::Fn("route-report", &[ReportEmit]);

	Ok(ManifestChanged || ReportChanged)
}

/// Every name the three tiers know, grouped by the tier that owns it.
fn Scan(LandRoot:&Path) -> Type<Vec<Route::Struct>> {
	let mut Routes:Vec<Route::Struct> = Vec::new();

	Routes.extend(MountainRoutes(LandRoot)?);

	Routes.extend(StockRoutes(LandRoot)?);

	Routes.extend(FallbackRoutes(LandRoot)?);

	Routes.sort_by(|Left, Right| {
		Left.Component
			.cmp(&Right.Component)
			.then_with(|| Left.Name.cmp(&Right.Name))
	});

	Ok(Routes)
}

/// The tier-1 methods a Mountain request arm handles.
fn MountainRoutes(LandRoot:&Path) -> Type<Vec<Route::Struct>> {
	let Directory = LandRoot.join(Mountain);

	let Line =
		Compile(r#"^\s*"[A-Za-z$._:]+"(\s*\|\s*"[A-Za-z$._:]+")*\s*=>"#)?;

	let Name = Compile(r#""([A-Za-z$._:]+)""#)?;

	let Entries = match fs::read_dir(&Directory) {
		Ok(Entries) => Entries,

		Err(_) => return Ok(Vec::new()),
	};

	let Paths:Vec<PathBuf> = Entries
		.filter_map(|Each| Each.ok().map(|Entry| Entry.path()))
		.filter(|At| {
			(At).extension().and_then(|Each| Each.to_str()) == Some("rs")
		})
		.collect();

	// Each request-arm file is its own read and regex pass, so the scan runs
	// on the pool and the routes are merged in directory order.
	let PerFile:Vec<Vec<Route::Struct>> = crate::Runtime::Pool::Fn(
		&Paths,
		|At:&PathBuf| -> Type<Vec<Route::Struct>> {
			let Text = match fs::read_to_string(At) {
				Ok(Text) => Text,

				Err(_) => return Ok(Vec::new()),
			};

			let mut Out:Vec<Route::Struct> = Vec::new();

			for Each in Text.lines() {
				if !Line.is_match(Each) {
					continue;
				}

				for Capture in Name.captures_iter(Each) {
					Out.push(Route::Struct {
						Name:Capture[1].to_string(),
						Path:Relative(LandRoot, At),
						Component:"Mountain".to_string(),
					});
				}
			}

			Ok(Out)
		},
	)?;

	Ok(PerFile.into_iter().flatten().collect())
}

/// The tier-2 exports the stock lift file declares.
fn StockRoutes(LandRoot:&Path) -> Type<Vec<Route::Struct>> {
	let At = LandRoot.join(StockLift);

	// The stock lift is a tier-2 upstream file: a checkout that does not carry
	// it has no tier-2 routes, which is a fact about the tree rather than a
	// failure. Every other read error is a failure, because swallowing it would
	// report "no tier-2 routes" for a file that exists and could not be read.
	let Text = match fs::read_to_string(&At) {
		Ok(Text) => Text,

		Err(Cause) => {
			match Cause.kind() {
				std::io::ErrorKind::NotFound => return Ok(Vec::new()),

				_ => {
					return Err(Enum::Manifest(format!(
						"{}: {}",
						At.display(),
						Cause
					)));
				},
			}
		},
	};

	let Direct =
		Compile(r"^export (?:function|const|class) ([A-Z][A-Za-z0-9]+)")?;

	let Aliased = Compile(r"as ([A-Z][A-Za-z0-9]+)")?;

	let Named = Compile(r"export \{ ([A-Z][A-Za-z0-9]+)")?;

	let mut Out:Vec<Route::Struct> = Vec::new();

	for Each in Text.lines() {
		for Capture in Direct.captures_iter(Each) {
			Out.push(Route::Struct {
				Name:Capture[1].to_string(),
				Path:Relative(LandRoot, &At),
				Component:"StockLift".to_string(),
			});
		}

		for Capture in Aliased.captures_iter(Each) {
			Out.push(Route::Struct {
				Name:Capture[1].to_string(),
				Path:Relative(LandRoot, &At),
				Component:"StockLift".to_string(),
			});
		}

		for Capture in Named.captures_iter(Each) {
			Out.push(Route::Struct {
				Name:Capture[1].to_string(),
				Path:Relative(LandRoot, &At),
				Component:"StockLift".to_string(),
			});
		}
	}

	Ok(Out)
}

/// The tier-3 exports the bespoke fallback files declare.
fn FallbackRoutes(LandRoot:&Path) -> Type<Vec<Route::Struct>> {
	let Directory = LandRoot.join(Fallback);

	let Export =
		Compile(r"^export (?:async function|function) ([A-Za-z][A-Za-z0-9]+)")?;

	let Found = crate::Runtime::Walk::Fn(
		&Directory,
		|_:&Entry| true,
		|Entry:&Entry| {
			Entry.File && Entry.Name.to_string_lossy().ends_with("Fallback.ts")
		},
	);

	// Each fallback file is its own read and regex pass, so the scan runs on
	// the pool and the routes are merged in walk order.
	let PerFile:Vec<Vec<Route::Struct>> = crate::Runtime::Pool::Fn(
		&Found.Paths,
		|At:&PathBuf| -> Type<Vec<Route::Struct>> {
			let Text = match fs::read_to_string(At) {
				Ok(Text) => Text,

				Err(_) => return Ok(Vec::new()),
			};

			let mut Out:Vec<Route::Struct> = Vec::new();

			for Each in Text.lines() {
				for Capture in Export.captures_iter(Each) {
					Out.push(Route::Struct {
						Name:Capture[1].to_string(),
						Path:Relative(LandRoot, At),
						Component:"Cocoon".to_string(),
					});
				}
			}

			Ok(Out)
		},
	)?;

	Ok(PerFile.into_iter().flatten().collect())
}

/// The names one tier owns, deduplicated and sorted.
fn Names(Routes:&[Route::Struct], Component:&str) -> BTreeSet<String> {
	let mut Out:BTreeSet<String> = BTreeSet::new();

	for Each in Routes {
		if Each.Component == Component {
			Out.insert(Each.Name.clone());
		}
	}

	Out
}

/// One newline-separated list as a TypeScript `Set` literal.
fn Set(Names:&BTreeSet<String>) -> String {
	if Names.is_empty() {
		return "new Set<string>()".to_string();
	}

	let Values:Vec<String> =
		Names.iter().map(|Each| format!("\"{}\"", Each)).collect();

	format!("new Set<string>([{}])", Values.join(","))
}

/// Render the TypeScript manifest.
fn RenderManifest(Routes:&[Route::Struct]) -> String {
	let MountainNames = Names(Routes, "Mountain");

	let Stock = Names(Routes, "StockLift");

	let Bespoke = Names(Routes, "Cocoon");

	let mut Out = String::new();

	Out.push_str(concat!(
		"// GENERATED FILE - do NOT edit by hand.\n",
		"//\n",
		"// Module:       Generated/RouteManifest\n",
		"// Regenerated:  Maintain Codegen Route\n",
		"// Purpose:      three sets of method / function names ",
		"representing the\n",
		"//               four-tier routing hierarchy:\n",
		"//\n",
		"//   MountainMethods       tier 1. Rust handlers scanned from\n",
		"//                         \
		 Element/Mountain/Configuration/Source/Track/Effect/",
		"CreateEffectForRequest/<Domain>.rs\n",
		"//   StockLiftExports      tier 2. Pure functions lifted from ",
		"stock\n",
		"//                         VS Code via Element/Cocoon/Source/",
		"Services/Handler/VSCodeAPI/StockLift.ts\n",
		"//   BespokeCocoonMethods  tier 3. Hand-rolled Node fallbacks\n",
		"//                         discovered in files named ",
		"<Method>Fallback.ts under the VSCodeAPI tree.\n",
		"//\n",
		"// Tier 4 (unavailable) is implicit: any method not in tiers 1-3 ",
		"MUST\n",
		"// throw Services.DualTrack.NotImplementedError via ",
		"MarkUnavailable().\n",
		"//\n",
		"// File uses // (line comments) rather than a TSDoc /** ... */ ",
		"block\n",
		"// because documentation strings that include glob patterns with ",
		"the\n",
		"// two-asterisk-slash sequence would prematurely close a block ",
		"comment\n",
		"// and break esbuild parsing (the build failure this very file ",
		"caused\n",
		"// on first emission).\n",
		"//\n",
	));

	Out.push_str(
		"// Generated by Maintain::Codegen::RouteManifest - do not edit.\n\n",
	);

	Out.push_str(concat!(
		"/** Mountain-side RPC method names known to have a Rust ",
		"handler. */\n",
	));

	Out.push_str(&format!(
		"export const MountainMethods: ReadonlySet<string> = {};\n\n",
		Set(&MountainNames)
	));

	Out.push_str("/** StockLift exports (tier 2). */\n");

	Out.push_str(&format!(
		"export const StockLiftExports: ReadonlySet<string> = {};\n\n",
		Set(&Stock)
	));

	Out.push_str("/** Cocoon bespoke Node fallback exports (tier 3). */\n");

	Out.push_str(&format!(
		"export const BespokeCocoonMethods: ReadonlySet<string> = {};\n\n",
		Set(&Bespoke)
	));

	Out.push_str(concat!(
		"/** Summary counts - used by DualTrack for boot-time banner. ",
		"*/\n",
	));

	Out.push_str("export const RouteManifestSummary = {\n");

	Out.push_str(&format!("\tmountain: {},\n", MountainNames.len()));

	Out.push_str(&format!("\tstockLift: {},\n", Stock.len()));

	Out.push_str(&format!("\tbespoke: {},\n", Bespoke.len()));

	Out.push_str("} as const;\n");

	Out
}

/// Render the human-readable coverage report.
fn RenderReport(Routes:&[Route::Struct]) -> String {
	let MountainNames = Names(Routes, "Mountain");

	let Stock = Names(Routes, "StockLift");

	let Bespoke = Names(Routes, "Cocoon");

	let mut Out = String::new();

	Out.push_str("# Route Manifest - coverage report\n\n");

	Out.push_str("_Generated by Maintain::Codegen::RouteManifest._\n\n");

	Out.push_str("## Totals\n\n");

	Out.push_str("| Tier | Count | Source |\n");

	Out.push_str("|---|---:|---|\n");

	Out.push_str(&format!(
		concat!(
			"| 1 - Mountain (Rust) | {} | `Track/Effect/",
			"CreateEffectForRequest/*.rs` |\n"
		),
		MountainNames.len()
	));

	Out.push_str(&format!(
		"| 2 - Stock VS Code | {} | `StockLift.ts` |\n",
		Stock.len()
	));

	Out.push_str(&format!(
		"| 3 - Cocoon bespoke | {} | `*Fallback.ts` |\n\n",
		Bespoke.len()
	));

	Out.push_str("## Tier 1 methods (Mountain-handled)\n\n");

	PushList(&mut Out, &MountainNames, "");

	Out.push_str("\n## Tier 2 exports (stock VS Code lifted)\n\n");

	PushList(&mut Out, &Stock, "StockLift.");

	Out.push_str("\n## Tier 3 exports (Cocoon bespoke Node)\n\n");

	PushList(&mut Out, &Bespoke, "");

	Out.push_str("\n## Progressive migration hint\n\n");

	Out.push_str(concat!(
		"- Methods that appear in tiers 2 or 3 but NOT in tier 1 are\n",
		"  candidates to re-implement in Mountain Rust for performance.\n",
		"- Hand-rolled tier-3 functions are candidates to replace with\n",
		"  stock-VS-Code lifts (tier 2) if a pure stock equivalent ",
		"exists.\n",
		"- The `dual-track` dev-log tag at runtime shows which tier\n",
		"  each real dispatch took. Compare against this manifest to\n",
		"  find mismatches (e.g. manifest says tier 1 but dispatch took\n",
		"  tier 3 - manifest is stale, rerun this script).\n",
	));

	Out
}

/// One list of names as the report's bullets.
fn PushList(Out:&mut String, Names:&BTreeSet<String>, Prefix:&str) {
	if Names.is_empty() {
		Out.push_str("_none_\n");

		return;
	}

	for Each in Names {
		Out.push_str(&format!("- `{}{}`\n", Prefix, Each));
	}
}

/// Compile one scan pattern.
fn Compile(Pattern:&str) -> Type<Regex> {
	Regex::new(Pattern).map_err(|Cause| Enum::Manifest(Cause.to_string()))
}

/// One path relative to the Land root.
fn Relative(LandRoot:&Path, At:&Path) -> String {
	match At.strip_prefix(LandRoot) {
		Ok(Rest) => Rest.display().to_string(),

		Err(_) => At.display().to_string(),
	}
}

/// Whether the bytes on disk differ from the bytes a run would write.
fn Differs(At:&Path, Bytes:&[u8]) -> Type<bool> {
	let Existing = match fs::read(At) {
		Ok(Existing) => Existing,

		Err(Cause) => {
			match Cause.kind() {
				std::io::ErrorKind::NotFound => Vec::new(),

				_ => return Err(Enum::IO(Cause)),
			}
		},
	};

	Ok(Existing != Bytes)
}

/// Write one text file, and report whether it changed.
fn Write(At:&Path, Content:&str) -> Type<bool> {
	let Changed = Differs(At, Content.as_bytes())?;

	if !Changed {
		return Ok(false);
	}

	match At.parent() {
		Some(Parent) => {
			fs::create_dir_all(Parent)?;
		},

		None => {},
	}

	fs::write(At, Content)?;

	Ok(true)
}
