//! # Build::Variant: resolve one shell variant at build time
//!
//! ## Contract
//!
//! - `Resolve(&Path, Option<&str>, Option<&str>, Option<&str>) ->
//!   Type<Resolution>`: accepts one shell variant name (or a `+`-joined flavor
//!   expression), maps it to its shell page, workbench entry, workbench flags
//!   and `.env.Land.*` flavor overlays, rejects mutually exclusive overlays,
//!   and resolves the tier table and flavor digest before any build starts.
//! - `MUST` accept exactly the ten shell names declared by Sky's
//!   `Source/Shell/RouteShell.ts` `ShellTable` (the mapping onto Wind's single
//!   Route manifest); `Route_Of(Shell)` returns that shell's representative
//!   Wind route id and `Apply_Shell` writes `LandRoute` alongside the canonical
//!   `Variant`/`Pack`/`Boot`/flags.
//! - `Route_Env(Name) -> Result<Vec<(&'static str, String)>, String>`: resolves
//!   a `Pages --Variant` value to the Route record env for Sky's astro build: a
//!   Wind route id (`R1`..`R43`) or preset becomes `LandRoute=<record>`, a
//!   shell name becomes `LandRoute=<Route_Of(Shell)>` + `Variant=<canonical>`,
//!   empty stays empty, and anything else is refused naming the known shells,
//!   routes and presets.
//! - `MUST` reject `RustOnly`, `NodeFirst` and `Full` selected together.
//! - `MUST` print the resolved shell, workbench entry, tier table and flavor
//!   digest so a build has one auditable answer.
//!
//! ## Limits
//!
//! - Does not compile or bundle; it resolves the inputs the build consumes.
//! - Reads the `.env.Land*` files through `Codegen::Product::Environment` and
//!   then applies only the flavor overlay files named by the resolution.
//! - Does not infer a shell from a workbench flag when no variant is named.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use crate::Runtime::Error::{Enum, Result::Type};

/// The ten shell variants declared by Sky's `Source/Shell/RouteShell.ts`
/// `ShellTable`.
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
pub const Presets:&[&str] = &[
	"Server", "Static", "Sidecar", "Bundled", "IPC", "Remote", "Legacy",

	"Embedded", "Minimal", "Headless", "Worker", "Offline",
];

/// The representative Wind route id of a shell variant
/// (`RouteShell.ShellTable`).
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

/// Canonicalise a Wind route id (`R1`..`R43`) or preset name; `None` when it is
/// neither.
pub fn Canonical_Route(Name:&str) -> Option<String> {

	let Trimmed = Name.trim();

	let Lower = Trimmed.to_ascii_lowercase();

	if let Some(Digits) = Lower.strip_prefix('r') {
		if !Digits.is_empty()

			&& Digits.chars().all(|Each| Each.is_ascii_digit())

		{
			let Number:u32 = Digits.parse().ok()?;

			if (1..=43).contains(&Number) {
				return Some(format!("R{Number}"));
			}

			return None;
		}
	}

	Presets
		.iter()
		.copied()
		.find(|Each| Each.eq_ignore_ascii_case(Trimmed))
		.map(str::to_string)
}

/// Resolve a `Pages --Variant` value to the Route record env for Sky's astro
/// build.
///
/// # Errors
///
/// Returns `Enum::Refused` when the value is neither empty, a Wind route id
/// (`R1`..`R43`), a Wind preset, nor one of the ten shell names.
pub fn Route_Env(Name:&str) -> Type<Vec<(&'static str, String)>> {

	let Trimmed = Name.trim();

	if Trimmed.is_empty() {
		return Ok(Vec::new());
	}

	if let Some(Route) = Canonical_Route(Trimmed) {
		return Ok(vec![("LandRoute", Route)]);
	}

	if let Some(Shell) = Find_Shell(Trimmed) {
		return Ok(vec![
			("LandRoute", Route_Of(Shell).to_string()),

			("Variant", Shell.to_string()),
		]);
	}

	Err(Enum::Refused(format!(
		"Unknown Variant '{Trimmed}'. Known variants: {}; routes: R1-R43; presets: {}",

		Shells.join(", "),

		Presets.join(", "),
	)))
}

/// The flavor overlays that cannot be selected together.
const Exclusive:&[&str] = &["RustOnly", "NodeFirst", "Full"];

/// The flavor overlays this resolver knows how to load.
const Flavors:&[&str] = &["RustOnly", "NodeFirst", "Full", "Bundled"];

/// One resolved variant, ready for the build to consume.
#[derive(Debug, Clone)]
pub struct Resolution {

	/// The canonical shell name.
	pub Variant:String,

	/// The shell page relative to the Land root.
	pub Shell:String,

	/// The workbench entry relative to the Land root.
	pub Workbench:String,

	/// The selected flavor overlays, in application order.
	pub Flavor:Vec<String>,

	/// The resolved environment the build receives.
	pub Environment:BBTreeMap<String, String>,

	/// The resolved `Tier*` table, sorted by key.
	pub Tiers:BBTreeMap<String, String>,

	/// The stable digest of the resolved flavor.
	pub Digest:String,
}

/// Resolve one shell variant and its flavor overlays.
///
/// # Errors
///
/// Returns `Enum::Refused` when the variant or a flavor name is unknown, when
/// mutually exclusive overlays are selected, or when an overlay file is
/// unreadable or malformed.
pub fn Resolve(
	LandRoot:&Path,

	Variant:Option<&str>,

	Flavor:Option<&str>,

	Profile:Option<&str>,
) -> Type<Resolution> {

	let Requested = Variant.map(str::trim).filter(|Each| !Each.is_empty());

	let NamedShell = Requested.and_then(Find_Shell);

	// A variant that is not one of Sky's shell names may be a flavor expression
	// such as `RustOnly+NodeFirst`. Keep the shell at the default so a conflict
	// is reported before the build asks for a profile.
	let (Shell, FlavorSpec) = match (Requested, NamedShell) {
		(Some(Name), Some(Shell)) => {
			(Shell.to_string(), Flavor.map(str::to_string))
		},

		(Some(Name), None) => {
			if !Looks_Like_Flavor(Name) {
				return Err(Enum::Refused(format!(
					"Unknown Variant '{Name}'. Known variants: {}",

					Shells.join(", ")
				)));
			}

			("Mountain".to_string(), Some(Name.to_string()))
		},

		(None, _) => ("Mountain".to_string(), Flavor.map(str::to_string)),
	};

	let mut Selected =
		match FlavorSpec.as_deref().filter(|Each| !Each.trim().is_empty()) {
			Some(Spec) => Parse_Flavor(Spec)?,

			None => Default_Flavor(&Shell),
		};

	// A bundled shell always carries the Bundled overlay, even when an explicit
	// flavor list was supplied.
	if Shell.starts_with("Bundled/")

		&& !Selected.iter().any(|Each| Each == "Bundled")

	{
		Selected.push("Bundled".to_string());
	}

	Validate_Flavor(&Selected)?;

	let Release = Profile.is_some_and(|Name| {
		let Lower = Name.to_ascii_lowercase();

		Lower.contains("release") || Lower.contains("production")
	});

	let Base = crate::Codegen::Product::Environment::WithProduction(
		LandRoot, Release,
	)?;

	let mut Environment:BBTreeMap<String, String> = Base.into_iter().collect();

	for Name in &Selected {
		Apply_Overlay(LandRoot, Name, &mut Environment)?;
	}

	Apply_Shell(&Shell, &mut Environment);

	let Tiers:BBTreeMap<String, String> = Environment
		.iter()
		.filter(|(Key, _)| Key.starts_with("Tier"))
		.map(|(Key, Value)| (Key.clone(), Value.clone()))
		.collect();

	let Workbench = Workbench_Entry(&Shell);

	let Shell_Page = Shell_Page(&Shell);

	let ProductFlavor =
		Environment.get("ProductFlavor").cloned().unwrap_or_default();

	let Digest = Digest_Of(
		&Shell,

		&Shell_Page,

		&Workbench,

		&Selected,

		&Environment,

		&Tiers,
	);

	Ok(Resolution {
		Variant:Shell,
		Shell:Shell_Page,
		Workbench,
		Flavor:Selected,
		Environment,
		Tiers,
		Digest,
	})
}

/// Print the resolved variant, its entry points, tier table and flavor digest.
pub fn Print(Resolution:&Resolution) {

	println!("\nResolved Variant: {}", Resolution.Variant);

	println!("Shell: {}", Resolution.Shell);

	println!("Workbench: {}", Resolution.Workbench);

	let Flavor = match Resolution.Flavor.is_empty() {
		true => "Default".to_string(),

		false => Resolution.Flavor.join("+"),
	};

	println!("Flavor: {}", Flavor);

	println!("Flavor Digest: {}", Resolution.Digest);

	println!("Resolved Tiers:");

	for (Key, Value) in &Resolution.Tiers {
		println!("  {} = {}", Key, Value);
	}
}

/// The default build profile for a shell variant.
pub fn Default_Profile(Shell:&str) -> String {

	match Shell {
		"Browser" | "BrowserProxy" | "Node" => "debug".to_string(),

		"Electron" => "debug-electron".to_string(),

		_ => "debug-mountain".to_string(),
	}
}

/// Find a shell name case-insensitively.
fn Find_Shell(Name:&str) -> Option<&'static str> {

	Shells.iter().copied().find(|Each| Each.eq_ignore_ascii_case(Name))
}

/// Whether a requested value names a known flavor overlay.
fn Looks_Like_Flavor(Name:&str) -> bool {

	Name.split(['+', ',']).map(str::trim).filter(|Each| !Each.is_empty()).all(
		|Each| Flavors.iter().any(|Known| Known.eq_ignore_ascii_case(Each)),
	)
}

/// Parse a `+` or `,` separated flavor expression into canonical names.
fn Parse_Flavor(Spec:&str) -> Type<Vec<String>> {

	let mut Out:Vec<String> = Vec::new();

	for Raw in Spec.split(['+', ',']) {
		let Name = Raw.trim();

		if Name.is_empty() {
			continue;
		}

		let Known = Flavors
			.iter()
			.copied()
			.find(|Each| Each.eq_ignore_ascii_case(Name))
			.ok_or_else(|| {
				Enum::Refused(format!(
					"Unknown Flavor '{Name}'. Known flavors: {}",

					Flavors.join(", ")
				))
			})?;

		if !Out.iter().any(|Each| Each == Known) {
			Out.push(Known.to_string());
		}
	}

	Ok(Out)
}

/// The flavor overlays a shell variant selects when none are named.
fn Default_Flavor(Shell:&str) -> Vec<String> {

	match Shell {
		"Node" => vec!["NodeFirst".to_string()],

		"Mountain" | "Mountain/WebviewHost" => vec!["RustOnly".to_string()],

		"Electron" => vec!["Full".to_string()],

		"Bundled/Browser" | "Bundled/Electron" | "Bundled/Sessions"
		| "Bundled/Workbench" => {
			vec!["Full".to_string(), "Bundled".to_string()]
		},

		_ => Vec::new(),
	}
}

/// Reject mutually exclusive flavor overlays.
fn Validate_Flavor(Selected:&[String]) -> Type<()> {

	let Chosen:Vec<&str> = Exclusive
		.iter()
		.copied()
		.filter(|Each| Selected.iter().any(|Name| Name == Each))
		.collect();

	if Chosen.len() > 1 {
		return Err(Enum::Refused(format!(
			"Conflicting flavor overlays: {} are mutually exclusive",

			Chosen.join(" + ")
		)));
	}

	Ok(())
}

/// Apply one `.env.Land.<Flavor>` overlay to the resolved environment.
fn Apply_Overlay(
	LandRoot:&Path,

	Name:&str,

	Environment:&mut BBTreeMap<String, String>,
) -> Type<()> {

	let At = LandRoot.join(format!(".env.Land.{Name}"));

	let Text = std::fs::read_to_string(&At).map_err(|Cause| {
		Enum::Refused(format!(
			"Flavor overlay {Name} is unreadable at {}: {Cause}",

			At.display()
		))
	})?;

	for (Index, Raw) in Text.lines().enumerate() {
		let Trimmed = Raw.trim();

		if Trimmed.is_empty() || Trimmed.starts_with('#') {
			continue;
		}

		let Trimmed = Trimmed.strip_prefix("export ").unwrap_or(Trimmed).trim();

		let (Key, Value) = Trimmed.split_once('=').ok_or_else(|| {
			Enum::Refused(format!(
				"{}:{}: expected key=value",

				At.display(),

				Index + 1
			))
		})?;

		let Key = Key.trim();

		let Value = Unquote(Value.trim());

		Environment.insert(Key.to_string(), Value);
	}

	Ok(())
}

/// Strip one pair of matching quotes from an env value.
fn Unquote(Value:&str) -> String {

	if Value.len() >= 2
		&& ((Value.starts_with('"') && Value.ends_with('"'))
			|| (Value.starts_with('\'') && Value.ends_with('\'')))

	{
		Value[1..Value.len() - 1].to_string()
	} else {
		Value.to_string()
	}
}

/// Apply the shell's workbench flags, pack selection, `Variant` and
/// `LandRoute`.
pub fn Apply_Shell(Shell:&str, Environment:&mut BBTreeMap<String, String>) {

	for Key in [
		"Browser",

		"BrowserProxy",

		"Electron",

		"Mountain",

		"Wind",

		"Pack",

		"Boot",

		"LandRoute",
	] {
		Environment.remove(Key);
	}

	let (Workbench, Pack, Boot) = match Shell {
		"Browser" => ("Browser", None, false),

		"BrowserProxy" => ("BrowserProxy", None, false),

		"Electron" => ("Electron", None, false),

		"Mountain" => ("Mountain", None, false),

		"Node" => ("Browser", None, false),

		"Bundled/Browser" => ("Browser", Some("browser"), true),

		"Bundled/Electron" => ("Electron", Some("electron"), true),

		"Bundled/Sessions" => ("Browser", Some("sessions"), true),

		"Bundled/Workbench" => ("Mountain", Some("workbench"), true),

		"Mountain/WebviewHost" => ("Mountain", None, false),

		_ => ("Mountain", None, false),
	};

	match Workbench {
		"Browser" => {
			Environment.insert("Browser".to_string(), "true".to_string());
		},

		"BrowserProxy" => {
			Environment.insert("Browser".to_string(), "true".to_string());

			Environment.insert("BrowserProxy".to_string(), "true".to_string());
		},

		"Electron" => {
			Environment.insert("Electron".to_string(), "true".to_string());
		},

		"Mountain" => {
			Environment.insert("Mountain".to_string(), "true".to_string());
		},

		_ => {},
	}

	Environment.insert("Variant".to_string(), Shell.to_string());

	Environment.insert("LandRoute".to_string(), Route_Of(Shell).to_string());

	Environment.insert("Pack".to_string(), Pack.unwrap_or("").to_string());

	Environment.insert(
		"Boot".to_string(),

		match Boot {
			true => "true".to_string(),

			false => "false".to_string(),
		},
	);
}

/// The workbench entry a shell variant compiles.
fn Workbench_Entry(Shell:&str) -> String {

	let Relative = match Shell {
		"Browser" => "Element/Sky/Source/Workbench/Browser.astro",

		"BrowserProxy" => {
			"Element/Sky/Source/Workbench/BrowserProxy/Layout.astro"
		},

		"Electron" => "Element/Sky/Source/Workbench/Electron/Layout.astro",

		"Mountain" => "Element/Sky/Source/Workbench/Mountain.astro",

		"Node" => "Element/Sky/Source/Workbench/Default.astro",

		"Bundled/Browser" => {
			"Element/Sky/Source/Workbench/Bundled/Browser/Entry.ts"
		},

		"Bundled/Electron" => {
			"Element/Sky/Source/Workbench/Bundled/Electron/Entry.ts"
		},

		"Bundled/Sessions" => {
			"Element/Sky/Source/Workbench/Bundled/Sessions/Entry.ts"
		},

		"Bundled/Workbench" => {
			"Element/Sky/Source/Workbench/Bundled/Workbench/Entry.ts"
		},

		"Mountain/WebviewHost" => {
			"Element/Sky/Source/Shell/Mountain/WebviewHost.astro"
		},

		_ => "Element/Sky/Source/Workbench/Mountain.astro",
	};

	Relative.to_string()
}

/// The shell page a shell variant emits.
fn Shell_Page(Shell:&str) -> String {

	let Relative = match Shell {
		"Browser" => "Element/Sky/Source/Shell/Browser.astro",

		"BrowserProxy" => "Element/Sky/Source/Shell/BrowserProxy.astro",

		"Electron" => "Element/Sky/Source/Shell/Electron.astro",

		"Mountain" => "Element/Sky/Source/Shell/Mountain.astro",

		"Node" => "Element/Sky/Source/Shell/Node.astro",

		"Bundled/Browser" => "Element/Sky/Source/Shell/Bundled/Browser.astro",

		"Bundled/Electron" => "Element/Sky/Source/Shell/Bundled/Electron.astro",

		"Bundled/Sessions" => "Element/Sky/Source/Shell/Bundled/Sessions.astro",

		"Bundled/Workbench" => {
			"Element/Sky/Source/Shell/Bundled/Workbench.astro"
		},

		"Mountain/WebviewHost" => {
			"Element/Sky/Source/Shell/Mountain/WebviewHost.astro"
		},

		_ => "Element/Sky/Source/Shell/Mountain.astro",
	};

	Relative.to_string()
}

/// The stable digest of the resolved flavor: entries, overlays and tiers.
fn Digest_Of(
	Shell:&str,

	ShellPage:&str,

	Workbench:&str,

	Flavor:&[String],

	Environment:&BBTreeMap<String, String>,

	Tiers:&BBTreeMap<String, String>,
) -> String {

	let mut Canonical = String::new();

	Canonical.push_str(&format!("Variant={Shell}\n"));

	Canonical.push_str(&format!(
		"LandRoute={}\n",

		Environment.get("LandRoute").map(String::as_str).unwrap_or("")
	));

	Canonical.push_str(&format!("Shell={ShellPage}\n"));

	Canonical.push_str(&format!("Workbench={Workbench}\n"));

	Canonical.push_str(&format!("Flavor={}\n", Flavor.join("+")));

	for Key in ["Pack", "Boot", "ProductFlavor"] {
		Canonical.push_str(&format!(
			"{Key}={}\n",

			Environment.get(Key).map(String::as_str).unwrap_or("")
		));
	}

	for (Key, Value) in Tiers {
		Canonical.push_str(&format!("{Key}={Value}\n"));
	}

	Projective::File::Digest_Of(&Canonical)
}
