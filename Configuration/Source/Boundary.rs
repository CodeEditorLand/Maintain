//! # Boundary: the Maintain plane boundary gate
//!
//! ## Contract
//!
//! - `Plane`: `"Maintenance"` - Maintain is the maintenance/control plane, not
//!   a Product Element, Research/Driver, Probe, Parity agent or Water/Route
//!   owner.
//! - `Owner`: `"Maintain"` - one owner for maintenance acts.
//! - `FORBIDDEN_TOKENS`: research/driver/Water artifacts Maintain must never
//!   reference (`Keys.json`, `Keys.rs`, `Research/`, `Classification.json`,
//!   `RouteState.json`, `Coverage.json`, `Parity.json`, `Replay.json`,
//!   `Unobservable.json`, `Water Emit`).
//! - `FORBIDDEN_DEPS`: crates Maintain must never depend on (`Water`, `Schema`,
//!   `Policy`, `Extension`, `Harness`, `Oracle`, `Shock`, `Coverage`, `Parity`,
//!   `Reverse`, `Flow`, `Addon`, `Script`, `Compile`, `Keys`, `Research`,
//!   `Driver`).
//! - `Scan_Text(Text) -> Vec<(usize, &'static str)>`: line-numbered hits of a
//!   forbidden token in code lines; `//` comments are not facts.
//! - `Deps_Of(Manifest) -> Vec<String>`: forbidden dependency names declared
//!   under `[dependencies]`, `[build-dependencies]` or `[dev-dependencies]`.
//! - `Package_Deps_Of(Manifest) -> Vec<String>`: forbidden package names
//!   declared under `dependencies`, `devDependencies`, `peerDependencies` or
//!   `optionalDependencies` in a `package.json` manifest.
//! - `ELEMENT_FORBIDDEN_FILES`: research/driver/Water artifact files no Element
//!   may keep under its own tree (`Keys.json`, `Keys.rs`,
//!   `Classification.json`, ledgers and generated contracts).
//! - `Report(LandRoot) -> Result<Summary, String>`: scans Maintain's
//!   `Configuration/Source` (and `Override`/`Generated` when present) and
//!   `Cargo.toml`, checks forbidden references, files, dependencies and `pub
//!   use` facades.
//! - `Summary::Passed`: no forbidden references, files, dependencies or
//!   facades.
//! - `Elements(LandRoot) -> Result<Vec<ElementSummary>, String>`: audits every
//!   Element for its README plane/owner declaration, forbidden references,
//!   files, `Cargo.toml` dependencies, `package.json` dependencies, `pub use`
//!   facades and `.Water_Emit.json` generated manifests; Mountain's Water tree
//!   is audited at `Configuration/Generated/Water`, while Vine and Cocoon keep
//!   their own `Configuration/Generated`.
//! - `Check_Elements(LandRoot) -> Result<String, String>`: hard cross-Element
//!   gate over `Elements`.
//! - `Check(LandRoot) -> Result<String, String>`: hard gate.
//! - `MUST NOT` read a Water/Route ledger or Research/Keys artifact to decide:
//!   the gate is a static boundary check over Maintain itself.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.
//! - Skips `Target`, `node_modules` and `.git` while walking.
//! - Does not validate Maintain's behaviour; it proves only that Maintain stays
//!   on the maintenance/control side of the boundary.

use std::path::{Path, PathBuf};

use toml::Value;

/// The plane Maintain belongs to.
pub const Plane:&str = "Maintenance";

/// The owner of maintenance acts.
pub const Owner:&str = "Maintain";

/// Research/driver/Water artifacts Maintain must never reference.
pub const FORBIDDEN_TOKENS:[&str; 10] = [
	"Keys.json",
	"Keys.rs",
	"Research/",
	"Classification.json",
	"RouteState.json",
	"Coverage.json",
	"Parity.json",
	"Replay.json",
	"Unobservable.json",
	"Water Emit",
];

/// Research/driver artifacts every product Element must never reference.
pub const ELEMENT_FORBIDDEN_TOKENS:[&str; 11] = [
	"Keys.json",
	"Keys.rs",
	"Research/",
	"ResearchKeys",
	"Classification.json",
	"Policy.json",
	"Schema.json",
	"Dictionary.json",
	"Protocol.json",
	"Shortcuts.json",
	"RouteState.json",
];

/// Crates Maintain must never depend on.
pub const FORBIDDEN_DEPS:[&str; 17] = [
	"Water",
	"Schema",
	"Policy",
	"Extension",
	"Harness",
	"Oracle",
	"Shock",
	"Coverage",
	"Parity",
	"Reverse",
	"Flow",
	"Addon",
	"Script",
	"Compile",
	"Keys",
	"Research",
	"Driver",
];

/// Artifact files no Element may keep under its own tree.
pub const ELEMENT_FORBIDDEN_FILES:[&str; 13] = [
	"Keys.json",
	"Keys.rs",
	"Classification.json",
	"RouteState.json",
	"Coverage.json",
	"Policy.json",
	"Schema.json",
	"Dictionary.json",
	"Protocol.json",
	"Shortcuts.json",
	"Parity.json",
	"Replay.json",
	"Unobservable.json",
];

/// Package-name segments no Element may depend on.
pub const FORBIDDEN_PACKAGE_TOKENS:[&str; 4] =
	["research", "keys", "water", "driver"];

/// Manifest file recording one generated tree's relative files.
pub const MANIFEST_NAME:&str = ".Water_Emit.json";

/// Maintain plane boundary report.
#[derive(Clone, Debug, Default)]
pub struct Summary {
	/// Product files scanned.
	pub Files_Scanned:usize,

	/// `file:line: token` rows where a code line references a forbidden token.
	pub Forbidden_Refs:Vec<String>,

	/// `Keys`/`Research`/Water ledger files found under `Configuration`.
	pub Research_Files:Vec<String>,

	/// Forbidden dependency names declared in `Cargo.toml`.
	pub Forbidden_Deps:Vec<String>,

	/// `pub use` facade lines found under `Configuration/Source`.
	pub Facades:Vec<String>,
}

impl Summary {
	/// Whether every Maintain boundary condition holds.
	pub fn Passed(&self) -> bool {
		self.Forbidden_Refs.is_empty()
			&& self.Research_Files.is_empty()
			&& self.Forbidden_Deps.is_empty()
			&& self.Facades.is_empty()
	}

	/// Deterministic one-line detail with every count.
	pub fn Detail(&self) -> String {
		format!(
			"plane {} owner {}; files {} scanned; forbidden refs {} files {} deps {}; facades {}",
			Plane,
			Owner,
			self.Files_Scanned,
			self.Forbidden_Refs.len(),
			self.Research_Files.len(),
			self.Forbidden_Deps.len(),
			self.Facades.len(),
		)
	}
}

/// Line-numbered hits of a forbidden token in code lines.
///
/// `//` comments are not facts and are skipped.
pub fn Scan_Text(Text:&str) -> Vec<(usize, &'static str)> {
	Scan_Tokens(Text, &FORBIDDEN_TOKENS)
}

/// Line-numbered hits of any token in `Tokens` in code lines.
fn Scan_Tokens(
	Text:&str,

	Tokens:&[&'static str],
) -> Vec<(usize, &'static str)> {
	let mut Out = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Trimmed = Line.trim_start();

		if Trimmed.starts_with("//")
			|| Trimmed.starts_with('*')
			|| Trimmed.starts_with("/*")
		{
			continue;
		}

		let Code = match Line.find("//") {
			Some(At) => &Line[..At],

			None => Line,
		};

		for Token in Tokens {
			if Code.contains(Token) {
				Out.push((Index + 1, *Token));
			}
		}
	}

	Out
}

/// Forbidden dependency names declared in a Cargo manifest.
pub fn Deps_Of(Manifest:&str) -> Vec<String> {
	let Ok(Parsed) = toml::from_str::<Value>(Manifest) else {
		return Vec::new();
	};

	let mut Out:Vec<String> = Vec::new();

	for Section in ["dependencies", "build-dependencies", "dev-dependencies"] {
		let Some(Table) = Parsed.get(Section).and_then(Value::as_table) else {
			continue;
		};

		for Name in Table.keys() {
			if FORBIDDEN_DEPS.contains(&Name.as_str()) {
				Out.push(format!("[{Section}]:{Name}"));
			}
		}
	}

	Out
}

/// Whether a package name crosses the research/keys/Water boundary.
fn Forbidden_Package(Name:&str) -> bool {
	let Lower = Name.to_ascii_lowercase();

	if {
		let Eliminated:String =
			Lower.chars().filter(|Each| Each.is_ascii_alphanumeric()).collect();

		Eliminated
	}
	.contains("researchkeys")
	{
		return true;
	}

	Lower
		.split(|Each:char| !Each.is_ascii_alphanumeric())
		.any(|Each| FORBIDDEN_PACKAGE_TOKENS.contains(&Each))
}

/// Forbidden package names declared in a `package.json` manifest.
pub fn Package_Deps_Of(Manifest:&str) -> Vec<String> {
	let Ok(Parsed) = Manifest.parse::<serde_json::Value>() else {
		return Vec::new();
	};

	let mut Out:Vec<String> = Vec::new();

	for Section in [
		"dependencies",
		"devDependencies",
		"peerDependencies",
		"optionalDependencies",
	] {
		let Some(Table) =
			Parsed.get(Section).and_then(serde_json::Value::as_object)
		else {
			continue;
		};

		for Name in Table.keys() {
			if Forbidden_Package(Name) {
				Out.push(format!("{Section}:{Name}"));
			}
		}
	}

	Out.sort();

	Out
}

/// Collects files under `Dir` whose path contains one of `Names`.
fn Named_Files(Dir:&Path, Names:&[&str], Out:&mut Vec<String>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			let Name =
				Path.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

			if Name == "Target" || Name == "node_modules" || Name == ".git" {
				continue;
			}

			if Name == "Research" {
				Out.push(Path.display().to_string());

				continue;
			}

			Named_Files(&Path, Names, Out);

			continue;
		}

		if Names.contains(
			&Path.file_name().and_then(|Each| Each.to_str()).unwrap_or(""),
		) {
			Out.push(Path.display().to_string());
		}
	}
}

/// Resolve the Maintain crate root from either LandRoot or MaintainRoot.
fn Crate_Root(LandRoot:&Path) -> PathBuf {
	let Candidate = LandRoot.join("Element/Maintain");

	match Candidate.is_dir() {
		true => Candidate,

		false => LandRoot.to_path_buf(),
	}
}

/// Scan Maintain and return its boundary summary.
///
/// # Errors
///
/// Returns an error when `Cargo.toml` cannot be read or parsed.
pub fn Report(LandRoot:&Path) -> Result<Summary, String> {
	let Root = Crate_Root(LandRoot);

	let ManifestPath = Root.join("Cargo.toml");

	let Manifest = std::fs::read_to_string(&ManifestPath)
		.map_err(|Cause| format!("{}: {Cause}", ManifestPath.display()))?;

	let mut Summary =
		Summary { Forbidden_Deps:Deps_Of(&Manifest), ..Summary::default() };

	Named_Files(
		&Root.join("Configuration"),
		&[
			"Keys.json",
			"Classification.json",
			"RouteState.json",
			"Coverage.json",
			"Parity.json",
			"Replay.json",
			"Unobservable.json",
		],
		&mut Summary.Research_Files,
	);

	let Sources = [
		Root.join("Configuration/Source"),
		Root.join("Configuration/Override"),
		Root.join("Configuration/Generated"),
	];

	for Source in Sources {
		if !Source.is_dir() {
			continue;
		}

		for File in Hosted::Walk::FilesAnySkipping::Fn(
			&Source,
			&["rs"],
			&["Target", "node_modules", ".git"],
		) {
			if File == Root.join("Configuration/Source/Boundary.rs") {
				continue;
			}

			let Text = std::fs::read_to_string(&File)
				.map_err(|Cause| format!("{}: {Cause}", File.display()))?;

			Summary.Files_Scanned += 1;

			for (Line, Token) in Scan_Text(&Text) {
				Summary
					.Forbidden_Refs
					.push(format!("{}:{Line}: {Token}", File.display()));
			}

			for (Index, Line) in Text.lines().enumerate() {
				if Line.trim_start().starts_with("pub use ") {
					Summary.Facades.push(format!(
						"{}:{}: {}",
						File.display(),
						Index + 1,
						Line.trim()
					));
				}
			}
		}
	}

	Summary.Forbidden_Refs.sort();

	Summary.Research_Files.sort();

	Summary.Forbidden_Deps.sort();

	Summary.Facades.sort();

	Ok(Summary)
}

/// Relative path with forward slashes from `Root`.
fn Relative_Text(Root:&Path, Path:&Path) -> String {
	Path.strip_prefix(Root).unwrap_or(Path).to_string_lossy().replace('\\', "/")
}

/// Whether `Relative` is Maintain's key-sorting formatter, not research keys.
fn Allowed_File(Element:&str, Relative:&str) -> bool {
	Element == "Maintain" && Relative == "Configuration/Source/Format/Keys.rs"
}

/// Audit one Element's generated tree against its `.Water_Emit.json`.
fn Check_Manifest(Generated:&Path, Out:&mut Vec<String>) {
	if !Generated.is_dir() {
		return;
	}

	let ManifestPath = Generated.join(MANIFEST_NAME);

	if !ManifestPath.is_file() {
		Out.push(format!("{}: missing {MANIFEST_NAME}", Generated.display()));

		return;
	}

	let Text = match std::fs::read_to_string(&ManifestPath) {
		Ok(Text) => Text,

		Err(Cause) => {
			Out.push(format!("{}: {Cause}", ManifestPath.display()));

			return;
		},
	};

	let Parsed:serde_json::Value = match serde_json::from_str(&Text) {
		Ok(Value) => Value,

		Err(Cause) => {
			Out.push(format!(
				"{}: invalid manifest: {Cause}",
				ManifestPath.display()
			));

			return;
		},
	};

	let Some(Files) = Parsed.get("files").and_then(serde_json::Value::as_array)
	else {
		Out.push(format!(
			"{}: manifest missing files array",
			ManifestPath.display()
		));

		return;
	};

	let mut Listed:Vec<String> = Vec::new();

	for Item in Files {
		match Item.as_str() {
			Some(Each) => Listed.push(Each.to_string()),

			None => {
				Out.push(format!(
					"{}: manifest file entry is not a string",
					ManifestPath.display()
				))
			},
		}
	}

	Listed.sort();

	Listed.dedup();

	for Relative in &Listed {
		if !Generated.join(Relative).is_file() {
			Out.push(format!(
				"{}: manifest lists missing file {Relative}",
				ManifestPath.display()
			));
		}
	}

	let mut Actual:Vec<String> =
		Hosted::Walk::FilesAnySkipping::Fn(Generated, &[], &[])
			.into_iter()
			.map(|Path| Relative_Text(Generated, &Path))
			.filter(|Relative| Relative != MANIFEST_NAME)
			.collect();

	Actual.sort();

	for Relative in Actual {
		if !Listed.contains(&Relative) {
			Out.push(format!(
				"{}: unlisted generated file {Relative}",
				ManifestPath.display()
			));
		}
	}
}

/// One Element's boundary summary.
#[derive(Clone, Debug, Default)]
pub struct ElementSummary {
	/// Element directory name.
	pub Name:String,

	/// Whether its README declares a plane/owner.
	pub Declared:bool,

	/// `file:line: token` rows where an Element code line references a
	/// forbidden token.
	pub Forbidden_Refs:Vec<String>,

	/// Forbidden artifact files found under the Element tree.
	pub Forbidden_Files:Vec<String>,

	/// Forbidden dependency names declared in its `Cargo.toml`.
	pub Forbidden_Deps:Vec<String>,

	/// Forbidden package names declared in its `package.json`.
	pub Forbidden_Packages:Vec<String>,

	/// `pub use` facade lines found under the Element tree.
	pub Facades:Vec<String>,

	/// `.Water_Emit.json` manifest violations under the Element's generated
	/// tree (`Configuration/Generated/Water` for Mountain).
	pub Manifests:Vec<String>,
}

/// The generated tree audited for one Element.
///
/// Mountain's Water-owned generated tree lives at
/// `Configuration/Generated/Water`; Vine and Cocoon keep their own Water trees
/// at `Configuration/Generated`.
fn Generated_Root(Entry:&Path, Name:&str) -> PathBuf {
	match Name {
		"Mountain" => Entry.join("Configuration/Generated/Water"),

		_ => Entry.join("Configuration/Generated"),
	}
}

impl ElementSummary {
	/// Whether the Element declares its plane and carries no forbidden
	/// artifacts.
	pub fn Passed(&self) -> bool {
		self.Declared
			&& self.Forbidden_Refs.is_empty()
			&& self.Forbidden_Files.is_empty()
			&& self.Forbidden_Deps.is_empty()
			&& self.Forbidden_Packages.is_empty()
			&& self.Facades.is_empty()
			&& self.Manifests.is_empty()
	}

	/// Deterministic one-line detail.
	pub fn Detail(&self) -> String {
		format!(
			"{}: declared {}; forbidden refs {} files {} deps {} packages {}; facades {}; manifests {}",
			self.Name,
			self.Declared,
			self.Forbidden_Refs.len(),
			self.Forbidden_Files.len(),
			self.Forbidden_Deps.len(),
			self.Forbidden_Packages.len(),
			self.Facades.len(),
			self.Manifests.len(),
		)
	}
}

/// Audit every Element for its plane/owner declaration and forbidden artifacts.
///
/// Water/Route is the owner of the Water ledgers and Research/Keys crate, so
/// its own ledger references are not treated as violations.
///
/// # Errors
///
/// Returns an error when an Element README or Cargo manifest cannot be read or
/// parsed.
pub fn Elements(LandRoot:&Path) -> Result<Vec<ElementSummary>, String> {
	let mut Out = Vec::new();

	for Entry in Hosted::Walk::Entries::Fn(&LandRoot.join("Element")) {
		let Some(Name) = Entry.file_name().and_then(|Each| Each.to_str())
		else {
			continue;
		};

		if !Entry.is_dir() || Name.starts_with('.') {
			continue;
		}

		let ReadmePath = Entry.join("README.md");

		let Readme = std::fs::read_to_string(&ReadmePath)
			.map_err(|Cause| format!("{}: {Cause}", ReadmePath.display()))?;

		let Declared = Readme.contains("Plane")
			&& (Readme.contains("Owner") || Readme.contains("Plane:"));

		let ManifestPath = Entry.join("Cargo.toml");

		let Forbidden_Deps = match ManifestPath.is_file() {
			true => {
				let Manifest = std::fs::read_to_string(&ManifestPath).map_err(
					|Cause| format!("{}: {Cause}", ManifestPath.display()),
				)?;

				match Name == "Water" {
					true => Vec::new(),

					false => Deps_Of(&Manifest),
				}
			},

			false => Vec::new(),
		};

		let PackagePath = Entry.join("package.json");

		let mut Forbidden_Packages = match PackagePath.is_file() {
			true => {
				let Package =
					std::fs::read_to_string(&PackagePath).map_err(|Cause| {
						format!("{}: {Cause}", PackagePath.display())
					})?;

				match Name == "Water" {
					true => Vec::new(),

					false => Package_Deps_Of(&Package),
				}
			},

			false => Vec::new(),
		};

		let mut Forbidden_Refs = Vec::new();

		let mut Forbidden_Files = Vec::new();

		let mut Facades = Vec::new();

		if Name != "Water" {
			for File in Hosted::Walk::FilesAnySkipping::Fn(
				&Entry,
				&[],
				&[
					"Target",
					"node_modules",
					".git",
					"Documentation",
					"Research",
					"Test",
				],
			) {
				let Some(FileName) =
					File.file_name().and_then(|Each| Each.to_str())
				else {
					continue;
				};

				if ELEMENT_FORBIDDEN_FILES.contains(&FileName) {
					if !Allowed_File(Name, &Relative_Text(&Entry, &File)) {
						Forbidden_Files.push(File.display().to_string());
					}
				}
			}
		}

		for File in Hosted::Walk::FilesAnySkipping::Fn(
			&Entry,
			&["rs", "ts"],
			&[
				"Target",
				"node_modules",
				".git",
				"Documentation",
				"Research",
				"Test",
			],
		) {
			if File.file_name().and_then(|Each| Each.to_str())
				== Some("Boundary.rs")
			{
				continue;
			}

			let Text = std::fs::read_to_string(&File)
				.map_err(|Cause| format!("{}: {Cause}", File.display()))?;

			if Name != "Water" {
				for (Line, Token) in
					Scan_Tokens(&Text, &ELEMENT_FORBIDDEN_TOKENS)
				{
					Forbidden_Refs
						.push(format!("{}:{Line}: {Token}", File.display()));
				}
			}

			for (Index, Line) in Text.lines().enumerate() {
				if Line.trim_start().starts_with("pub use ") {
					Facades.push(format!(
						"{}:{}: {}",
						File.display(),
						Index + 1,
						Line.trim()
					));
				}
			}
		}

		let mut Manifests = Vec::new();

		Check_Manifest(&Generated_Root(&Entry, Name), &mut Manifests);

		Forbidden_Refs.sort();

		Forbidden_Files.sort();

		Forbidden_Packages.sort();

		Facades.sort();

		Manifests.sort();

		Out.push(ElementSummary {
			Declared,
			Facades,
			Forbidden_Deps,
			Forbidden_Files,
			Forbidden_Packages,
			Forbidden_Refs,
			Manifests,
			Name:Name.to_string(),
		});
	}

	Ok(Out)
}

/// Run the hard cross-Element boundary gate.
///
/// # Errors
///
/// Returns the failing Element details when any Element is undeclared or
/// carries forbidden references/files/dependencies/packages/facades/manifests.
pub fn Check_Elements(LandRoot:&Path) -> Result<String, String> {
	let Summaries = Elements(LandRoot)?;

	let Failed:Vec<String> = Summaries
		.iter()
		.filter(|Each| !Each.Passed())
		.map(|Each| {
			let mut Parts = vec![Each.Detail()];

			if !Each.Forbidden_Refs.is_empty() {
				Parts.push(format!("refs: {}", Each.Forbidden_Refs.join(", ")));
			}

			if !Each.Forbidden_Files.is_empty() {
				Parts.push(format!(
					"files: {}",
					Each.Forbidden_Files.join(", ")
				));
			}

			if !Each.Forbidden_Deps.is_empty() {
				Parts.push(format!("deps: {}", Each.Forbidden_Deps.join(", ")));
			}

			if !Each.Forbidden_Packages.is_empty() {
				Parts.push(format!(
					"packages: {}",
					Each.Forbidden_Packages.join(", ")
				));
			}

			if !Each.Facades.is_empty() {
				Parts.push(format!("facades: {}", Each.Facades.join(", ")));
			}

			if !Each.Manifests.is_empty() {
				Parts.push(format!("manifests: {}", Each.Manifests.join(", ")));
			}

			Parts.join("; ")
		})
		.collect();

	match Failed.is_empty() {
		true => {
			Ok(format!(
				"{} Elements audited; all declare plane/owner and carry no forbidden artifacts",
				Summaries.len()
			))
		},

		false => {
			Err(format!(
				"{} Element boundary failure(s): {}",
				Failed.len(),
				Failed.join(" | ")
			))
		},
	}
}

/// Run the hard Maintain boundary gate.
///
/// # Errors
///
/// Returns the boundary detail when any forbidden reference, file, dependency
/// or facade is present, or when the report cannot be produced.
pub fn Check(LandRoot:&Path) -> Result<String, String> {
	let Summary = Report(LandRoot)?;

	match Summary.Passed() {
		true => Ok(Summary.Detail()),

		false => {
			let mut Parts:Vec<String> = Vec::new();

			if !Summary.Forbidden_Refs.is_empty() {
				Parts.push(format!(
					"forbidden refs: {}",
					Summary.Forbidden_Refs.join(", ")
				));
			}

			if !Summary.Research_Files.is_empty() {
				Parts.push(format!(
					"forbidden files: {}",
					Summary.Research_Files.join(", ")
				));
			}

			if !Summary.Forbidden_Deps.is_empty() {
				Parts.push(format!(
					"forbidden deps: {}",
					Summary.Forbidden_Deps.join(", ")
				));
			}

			if !Summary.Facades.is_empty() {
				Parts.push(format!("facades: {}", Summary.Facades.join(", ")));
			}

			Err(format!("{}; {}", Summary.Detail(), Parts.join("; ")))
		},
	}
}
