//! # Build::Route: Maintain Build profiles and overlays mapped onto the single Route record
//!
//! ## Contract
//!
//! - Reads the single Route record owned by
//!   `Element/Mountain/Configuration/Source/Route.rs` (`PRESETS` 15, `PROFILES`
//!   35, `OVERLAYS` 13) - nothing is copied or discarded here; a parse failure
//!   is `Enum::Refused` naming the file/table.
//! - `For_Profile(LandRoot, Profile) -> Option<Route_Row>`: maps every profile
//!   (existing and route profiles) through its preset to a Route/Variant row:
//!   `LandRoute` (representative Wind route id `R1`..`R43`), `Variant` (Sky
//!   shell variant), `Pack`/`Boot` (bundled packs), `Rest` (`Product` flavour)
//!   and `Overlays` (the `.env.Land.*` overlays the profile loads).
//! - `For_Overlay(LandRoot, Overlay) -> Option<Overlay_Row>`: maps every
//!   `.env.Land.*` overlay to its implied preset row (`Bundled` -> Bundled) or
//!   a tier-only row (`Preset: None`) - every overlay is preserved.
//! - `Env_Pairs(&Route_Row)` returns the env the build receives: `LandRoute`,
//!   `LandPreset`, `Variant`, `Pack`, `Boot`, `Product`.
//! - `Preset_Wind_Route(Preset)` maps Mountain's 15 presets to Wind route ids
//!   (`Bundled` R39, `Electron` R7, `Embedded` R30, `Headless` R33, `IPC` R5,
//!   `Minimal` R31, `Remote` R12, `Server` R2, `ServerBrowser` R1, `ServerNode`
//!   R33, `Sidecar` R3, `Sky` R25, `Static` R4, `Worker` R10, `WorkerBrowser`
//!   R22).
//! - `Shells`/`Presets`/`Route_Of(Shell)`: the single Sky shell list (the ten
//!   `Source/Shell/RouteShell.ts` `ShellTable` variants), the Wind route preset
//!   names and the shell -> representative Wind route id mapping
//!   (`ShellTable[Variant].RouteID`). Authored here rather than derived: the
//!   shell table lives in Sky's TypeScript and Wind's `RoutePresets` carries
//!   presets Mountain's `PRESETS` omits (`Legacy`, `Offline`), so neither can
//!   be read from the Route record; candidate Rest facts from
//!   `Sky/Source/Shell/RouteShell.ts` and `Wind/Source/Configuration/Route.ts`.
//!   `Build::Variant` re-exposes these names and declares none of its own.
//! - Bundled profiles (`*-bundled`) carry `Boot=true` and the pack of their
//!   layout (`electron`/`browser`/`workbench`); `debug-bundled-all` carries all
//!   four packs.
//! - `EXTRA_PROFILES` also preserves Wind's `release-server`, `release-sidecar`
//!   and `release-minimal` (in Wind `Profiles`, not in Mountain `PROFILES`).
//! - `MUST` refuse an unknown profile/overlay naming the known names.
//!
//! ## Limits
//!
//! - Parses the declared tuple tables of `Route.rs` (string tuples and
//!   `Some("X")`/`None`); it does not compile Mountain.
//! - Does not read `.env.Land*` files; overlays are names mapped to rows, the
//!   env merge stays in `Build::Variant`/`Configuration`.

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};

/// One Mountain route preset row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preset {
	pub Name:String,

	pub Shell:String,

	pub Workbench:String,

	pub ExtensionHost:String,

	pub Transport:String,

	pub Compile:String,
}

/// One profile -> preset row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
	pub Name:String,

	pub Preset:String,
}

/// One overlay -> implied preset row (`None` for tier-only overlays).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overlay {
	pub Name:String,

	pub Preset:Option<String>,
}

/// The parsed Route record tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tables {
	pub Presets:Vec<Preset>,

	pub Profiles:Vec<Profile>,

	pub Overlays:Vec<Overlay>,
}

/// One profile mapped onto a Route/Variant row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route_Row {
	pub Profile:String,

	pub Preset:String,

	pub LandRoute:String,

	pub Variant:String,

	pub Pack:String,

	pub Boot:bool,

	pub Rest:String,
}

/// One overlay mapped onto a Route/Variant row (or tier-only).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overlay_Row {
	pub Overlay:String,

	pub Preset:Option<String>,

	pub Row:Option<Route_Row>,
}

/// The single Route record source file, relative to the Land root.
pub const RECORD:&str = "Element/Mountain/Configuration/Source/Route.rs";

/// Configured profiles (`Land/.vscode/land-config.json`) that Mountain's
/// `PROFILES` table does not list yet: mapped here so none is discarded, to be
/// lifted into `Route.rs` by Mountain.
pub const EXTRA_PROFILES:[(&str, &str); 11] = [
	("oxc-bundle", "Bundled"),
	("swc-bundle", "Bundled"),
	("release-server", "Server"),
	("release-sidecar", "Sidecar"),
	("release-minimal", "Minimal"),
	// Presets Mountain's `PROFILES` does not name a profile for yet: each
	// preset stays reachable through `--Profile <name>`.
	("debug-server-node", "ServerNode"),
	("production-server-node", "ServerNode"),
	("debug-grove", "Grove"),
	("production-grove", "Grove"),
	("debug-grove-web", "GroveWeb"),
	("production-grove-web", "GroveWeb"),
];

/// Extract the `= [ ... ];` block after a `pub const <Name>` marker.
fn Block(Source:&str, Name:&str) -> Type<String> {
	let Marker = format!("pub const {Name}:");

	let At = Source.find(&Marker).ok_or_else(|| {
		Enum::Refused(format!("{RECORD}: missing table {Name}"))
	})?;

	let Rest = &Source[At..];

	let Start = Rest.find("= [").ok_or_else(|| {
		Enum::Refused(format!("{RECORD}: table {Name} has no `= [`"))
	})?;

	let Body = &Rest[Start + 3..];

	let mut Depth:usize = 1;

	let mut End = None;

	for (Index, Char) in Body.char_indices() {
		match Char {
			'[' => Depth += 1,

			']' => {
				Depth -= 1;

				if Depth == 0 {
					End = Some(Index);

					break;
				}
			},

			_ => {},
		}
	}

	let End = End.ok_or_else(|| {
		Enum::Refused(format!("{RECORD}: table {Name} is not closed"))
	})?;

	Ok(Body[..End].to_string())
}

/// Strip `//` line comments (outside string literals) so comment prose with
/// parentheses is not read as a tuple entry.
fn Strip_Comments(Text:&str) -> String {
	let mut Out = String::new();

	for Line in Text.lines() {
		let Bytes = Line.as_bytes();

		let mut InString = false;

		let mut Cut = Bytes.len();

		let mut Index = 0;

		while Index < Bytes.len() {
			match Bytes[Index] {
				b'"' => {
					InString = !InString;

					Index += 1;
				},

				b'/' if !InString
					&& Index + 1 < Bytes.len()
					&& Bytes[Index + 1] == b'/' =>
				{
					Cut = Index;

					break;
				},

				_ => Index += 1,
			}
		}

		Out.push_str(&Line[..Cut]);

		Out.push('\n');
	}

	Out
}

/// Split a table body into top-level `(...)` entries.
fn Entries(Body:&str) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	let mut Depth:usize = 0;

	let mut Start:Option<usize> = None;

	for (Index, Char) in Body.char_indices() {
		match Char {
			'(' => {
				if Depth == 0 {
					Start = Some(Index);
				}

				Depth += 1;
			},

			')' => {
				Depth = Depth.saturating_sub(1);

				if Depth == 0 {
					if let Some(Begin) = Start.take() {
						Out.push(Body[Begin..=Index].to_string());
					}
				}
			},

			_ => {},
		}
	}

	Out
}

/// Extract every quoted string in order.
fn Strings(Text:&str) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	let mut Chars = Text.chars().peekable();

	while let Some(Char) = Chars.next() {
		if Char != '"' {
			continue;
		}

		let mut Value = String::new();

		while let Some(Next) = Chars.next() {
			match Next {
				'\\' => {
					if let Some(Escaped) = Chars.next() {
						Value.push(Escaped);
					}
				},

				'"' => break,

				_ => Value.push(Next),
			}
		}

		Out.push(Value);
	}

	Out
}

/// Parse the Route record tables from
/// `Element/Mountain/Configuration/Source/Route.rs`.
///
/// # Errors
///
/// Returns `Enum::Refused` when the file is unreadable or a table is missing,
/// unclosed or malformed.
pub fn Tables(LandRoot:&Path) -> Type<Tables> {
	let At = LandRoot.join(RECORD);

	let Source = std::fs::read_to_string(&At).map_err(|Cause| {
		Enum::Refused(format!(
			"Route record {} unreadable: {Cause}",
			At.display()
		))
	})?;

	let Preset_Rows:Vec<Preset> =
		Entries(&Strip_Comments(&Block(&Source, "PRESETS")?))
			.into_iter()
			.map(|Entry| {
				let Parts = Strings(&Entry);

				if Parts.len() != 6 {
					return Err(Enum::Refused(format!(
						"{RECORD}: PRESETS entry expects 6 strings, got {Parts:?}"
					)));
				}

				Ok(Preset {
					Name:Parts[0].clone(),

					Shell:Parts[1].clone(),

					Workbench:Parts[2].clone(),

					ExtensionHost:Parts[3].clone(),

					Transport:Parts[4].clone(),

					Compile:Parts[5].clone(),
				})
			})
			.collect::<Result<Vec<_>, _>>()?;

	let Profiles:Vec<Profile> =
		Entries(&Strip_Comments(&Block(&Source, "PROFILES")?))
			.into_iter()
			.map(|Entry| {
				let Parts = Strings(&Entry);

				if Parts.len() != 2 {
					return Err(Enum::Refused(format!(
						"{RECORD}: PROFILES entry expects 2 strings, got {Parts:?}"
					)));
				}

				Ok(Profile { Name:Parts[0].clone(), Preset:Parts[1].clone() })
			})
			.collect::<Result<Vec<_>, _>>()?;

	let Overlays:Vec<Overlay> =
		Entries(&Strip_Comments(&Block(&Source, "OVERLAYS")?))
			.into_iter()
			.map(|Entry| {
				let Parts = Strings(&Entry);

				match Parts.len() {
					2 => {
						Ok(Overlay {
							Name:Parts[0].clone(),

							Preset:Some(Parts[1].clone()),
						})
					},

					1 => Ok(Overlay { Name:Parts[0].clone(), Preset:None }),

					_ => {
						Err(Enum::Refused(format!(
							"{RECORD}: OVERLAYS entry expects 1 or 2 strings, got {Parts:?}"
						)))
					},
				}
			})
			.collect::<Result<Vec<_>, _>>()?;

	Ok(Tables { Presets:Preset_Rows, Profiles, Overlays })
}

/// The ten shell variants declared by Sky's `Source/Shell/RouteShell.ts`
/// `ShellTable` (the mapping onto Wind's single Route manifest).
pub const Shells:&[&str] = &[
	"Browser",
	"BrowserProxy",
	"Electron",
	"Mountain",
	"Node",
	"Bundled/Browser",
	"Bundled/Electron",
	"Bundled/Sessions",
	"Bundled/Workbench",
	"Mountain/WebviewHost",
];

/// Wind route presets (the `LandRoute` names other than `R1`..`R43`).
///
/// Authored from Wind's `RoutePresets` (`Wind/Source/Configuration/Route.ts`),
/// not derived from Mountain's `PRESETS`: the record omits `Legacy` and
/// `Offline` and uses Mountain's own vocabulary.
pub const Presets:&[&str] = &[
	"Server", "Static", "Sidecar", "Bundled", "IPC", "Remote", "Legacy",
	"Embedded", "Minimal", "Headless", "Worker", "Offline",
];

/// The representative Wind route id of a shell variant
/// (`RouteShell.ShellTable[Variant].RouteID`).
pub fn Route_Of(Shell:&str) -> &'static str {
	match Shell {
		"Browser" => "R1",

		"BrowserProxy" => "R8",

		"Electron" => "R7",

		"Mountain" => "R3",

		"Node" => "R33",

		"Bundled/Browser" => "R40",

		"Bundled/Electron" => "R7",

		"Bundled/Sessions" => "R40",

		"Bundled/Workbench" => "R30",

		"Mountain/WebviewHost" => "R35",

		_ => "R3",
	}
}

/// The representative Wind route id for a Mountain preset.
pub fn Preset_Wind_Route(Preset:&str) -> &'static str {
	match Preset {
		"Bundled" => "R14",

		"Electron" => "R7",

		"Embedded" => "R30",

		"Grove" => "R6",

		"GroveWeb" => "R18",

		"Headless" => "R33",

		"IPC" => "R5",

		"Minimal" => "R31",

		"Remote" => "R12",

		"Server" => "R2",

		"ServerBrowser" => "R1",

		"ServerNode" => "R33",

		"Sidecar" => "R3",

		"Sky" => "R25",

		"Static" => "R4",

		"Worker" => "R10",

		"WorkerBrowser" => "R23",

		_ => "R3",
	}
}

/// The Rest `Product` flavour for a preset's compile set.
fn Rest_Of(Preset:&Preset) -> String {
	if Preset.Compile.contains("Server") {
		return "Server".to_string();
	}

	if Preset.Compile.contains("Desktop") {
		return "Desktop".to_string();
	}

	if Preset.Compile.contains("IPC") {
		return "IPC".to_string();
	}

	if Preset.Compile.contains("Static") {
		return "Static".to_string();
	}

	if Preset.Compile.contains("ExtensionHostWorker") {
		return "ExtensionHostWorker".to_string();
	}

	if Preset.Compile.contains("ExtensionHost") {
		return "ExtensionHost".to_string();
	}

	"Static".to_string()
}

/// Whether a profile name carries the bundled pack (`*-bundled`).
fn Is_Bundled_Profile(Name:&str) -> bool { Name.contains("bundled") }

/// Map a profile and its preset onto a Route/Variant row.
pub fn Row_Of(Profile:&str, Preset:&Preset) -> Route_Row {
	let BundledProfile = Is_Bundled_Profile(Profile);

	let (Variant, Pack, Boot) = match Preset.Shell.as_str() {
		"Tauri" => {
			if Preset.Workbench == "Bundled" || Preset.Workbench == "Embedded" {
				("Bundled/Workbench", "workbench", true)
			} else {
				("Mountain", "", false)
			}
		},

		"Browser" => {
			if Preset.Workbench == "Bundled" {
				("Bundled/Browser", "browser", true)
			} else if Preset.Workbench == "Sky" {
				("BrowserProxy", "", false)
			} else {
				("Browser", "", false)
			}
		},

		"Node" => ("Node", "", false),

		"Electron" => ("Electron", "", false),

		_ => ("Mountain", "", false),
	};

	let (Pack, Boot) = if BundledProfile {
		if Profile == "debug-bundled-all" {
			("electron browser sessions workbench".to_string(), true)
		} else if Pack.is_empty() {
			let Derived = match Variant {
				"Electron" => "electron",

				"Browser" => "browser",

				_ => "workbench",
			};

			(Derived.to_string(), true)
		} else {
			(Pack.to_string(), true)
		}
	} else {
		(Pack.to_string(), Boot)
	};

	Route_Row {
		Profile:Profile.to_string(),

		Preset:Preset.Name.clone(),

		LandRoute:Preset_Wind_Route(&Preset.Name).to_string(),

		Variant:Variant.to_string(),

		Pack,

		Boot,

		Rest:Rest_Of(Preset),
	}
}

/// Map one profile name onto its Route/Variant row; `None` for an unknown
/// profile.
///
/// # Errors
///
/// Returns `Enum::Refused` when the Route record cannot be parsed.
pub fn For_Profile(LandRoot:&Path, Profile:&str) -> Type<Option<Route_Row>> {
	let Tables = Tables(LandRoot)?;

	let Entry = match Tables.Profiles.iter().find(|Each| Each.Name == Profile) {
		Some(Each) => Each.Name.clone(),

		None => {
			let Extra =
				match EXTRA_PROFILES.iter().find(|Each| Each.0 == Profile) {
					Some(Each) => Each.1,

					None => return Ok(None),
				};

			let Preset = Tables
				.Presets
				.iter()
				.find(|Each| Each.Name == Extra)
				.ok_or_else(|| {
					Enum::Refused(format!(
						"{RECORD}: extra profile {Profile} names unknown preset {Extra}"
					))
				})?;

			return Ok(Some(Row_Of(Profile, Preset)));
		},
	};

	let PresetName = Tables
		.Profiles
		.iter()
		.find(|Each| Each.Name == Entry)
		.map(|Each| Each.Preset.clone())
		.unwrap_or_default();

	let Preset =
		Tables.Presets.iter().find(|Each| Each.Name == PresetName).ok_or_else(
			|| {
				Enum::Refused(format!(
					"{RECORD}: profile {Profile} names unknown preset {PresetName}"
				))
			},
		)?;

	Ok(Some(Row_Of(Profile, Preset)))
}

/// Map every profile onto its Route/Variant row (none discarded).
///
/// # Errors
///
/// Returns `Enum::Refused` when the Route record cannot be parsed.
pub fn All_Profiles(LandRoot:&Path) -> Type<Vec<Route_Row>> {
	let Tables = Tables(LandRoot)?;

	let mut Out:Vec<Route_Row> = Vec::new();

	for Entry in &Tables.Profiles {
		let Preset = Tables
			.Presets
			.iter()
			.find(|Each| Each.Name == Entry.Preset)
			.ok_or_else(|| {
				Enum::Refused(format!(
					"{RECORD}: profile {} names unknown preset {}",
					Entry.Name, Entry.Preset
				))
			})?;

		Out.push(Row_Of(&Entry.Name, Preset));
	}

	for (Name, PresetName) in EXTRA_PROFILES {
		if Out.iter().any(|Each| Each.Profile == *Name) {
			continue;
		}

		let Preset = Tables
			.Presets
			.iter()
			.find(|Each| Each.Name == *PresetName)
			.ok_or_else(|| {
				Enum::Refused(format!(
					"{RECORD}: extra profile {Name} names unknown preset {PresetName}"
				))
			})?;

		Out.push(Row_Of(Name, Preset));
	}

	Ok(Out)
}

/// Resolve one overlay entry from the record, or its `Production.<Base>`
/// sibling.
fn Resolve_Overlay(
	Tables:&Tables,

	Overlay:&str,
) -> Option<(Option<String>, Option<Route_Row>)> {
	let Lookup =
		|Name:&str| Tables.Overlays.iter().find(|Each| Each.Name == Name);

	let Entry = match Lookup(Overlay) {
		Some(Each) => Each,

		None => {
			match Overlay.strip_prefix("Production.") {
				Some(Base) => Lookup(Base)?,

				None => return None,
			}
		},
	};

	match &Entry.Preset {
		Some(Name) => {
			let Preset =
				Tables.Presets.iter().find(|Each| Each.Name == *Name)?;

			Some((
				Some(Name.clone()),
				Some(Row_Of(&format!("overlay-{Overlay}"), Preset)),
			))
		},

		None => Some((None, None)),
	}
}

/// Map one overlay name onto its Route/Variant row (tier-only overlays keep
/// `Preset: None`). A `Production.<Base>` sibling resolves through its base
/// overlay, so every existing `.env.Land.*` file is mapped.
///
/// # Errors
///
/// Returns `Enum::Refused` when the Route record cannot be parsed.
pub fn For_Overlay(LandRoot:&Path, Overlay:&str) -> Type<Option<Overlay_Row>> {
	let Tables = Tables(LandRoot)?;

	match Resolve_Overlay(&Tables, Overlay) {
		Some((Preset, Row)) => {
			Ok(Some(Overlay_Row { Overlay:Overlay.to_string(), Preset, Row }))
		},

		None => Ok(None),
	}
}

/// Map every overlay onto its Route/Variant row (none discarded, including the
/// `Production.<Base>` sibling files).
///
/// # Errors
///
/// Returns `Enum::Refused` when the Route record cannot be parsed.
pub fn All_Overlays(LandRoot:&Path) -> Type<Vec<Overlay_Row>> {
	let Tables = Tables(LandRoot)?;

	let mut Names:Vec<String> =
		Tables.Overlays.iter().map(|Each| Each.Name.clone()).collect();

	for Entry in &Tables.Overlays {
		let Sibling = format!("Production.{}", Entry.Name);

		if !Names.contains(&Sibling) && Entry.Name != "Production" {
			Names.push(Sibling);
		}
	}

	Names.sort();

	let mut Out:Vec<Overlay_Row> = Vec::new();

	for Name in Names {
		let (Preset, Row) =
			Resolve_Overlay(&Tables, &Name).ok_or_else(|| {
				Enum::Refused(format!(
					"{RECORD}: overlay {Name} does not resolve"
				))
			})?;

		Out.push(Overlay_Row { Overlay:Name, Preset, Row });
	}

	Ok(Out)
}

/// The env pairs a Route/Variant row contributes to the build.
///
/// `LandPreset` names the preset in Mountain's own vocabulary (`Server`,
/// `Sidecar`, ...) while `LandRoute` carries the Wind route id (`R2`, `R3`);
/// Mountain's build bakes the preset into its default route so the packaged
/// app opens the route it was built for.
pub fn Env_Pairs(Row:&Route_Row) -> Vec<(&'static str, String)> {
	vec![
		("LandRoute", Row.LandRoute.clone()),
		("LandPreset", Row.Preset.clone()),
		("Variant", Row.Variant.clone()),
		("Pack", Row.Pack.clone()),
		(
			"Boot",
			match Row.Boot {
				true => "true".to_string(),

				false => "false".to_string(),
			},
		),
		("Product", Row.Rest.clone()),
	]
}

/// The preset dimensions for a preset name (`Shell`, `Workbench`,
/// `ExtensionHost`, `Transport`, `Compile`) from the single Route record.
pub fn Preset_Row(LandRoot:&Path, Preset:&str) -> Type<Option<Preset>> {
	let Tables = Tables(LandRoot)?;

	Ok(Tables.Presets.into_iter().find(|Each| Each.Name == Preset))
}

/// One-line summary of a Route/Variant row for build output.
pub fn Summary(Row:&Route_Row) -> String {
	format!(
		"route {} preset={} LandRoute={} Variant={} Pack={} Boot={} Rest={}",
		Row.Profile,
		Row.Preset,
		Row.LandRoute,
		Row.Variant,
		match Row.Pack.is_empty() {
			true => "(empty)",

			false => Row.Pack.as_str(),
		},
		Row.Boot,
		Row.Rest
	)
}
