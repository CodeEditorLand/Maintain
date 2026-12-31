//! # Dependency::Project: read every pin target into one typed projection
//!
//! ## Contract
//!
//! - `Fn(Root) -> Struct`: read the root `Cargo.toml`, `package.json`,
//!   `.nvmrc`, `Element/Rest/package.json`, `pnpm-workspace.yaml`,
//!   `pnpm-lock.yaml`, `.gitmodules` and the upstream Editor `product.json`,
//!   `package.json` and `.nvmrc` into one projection.
//! - `Cargo` holds every versioned entry of `[workspace.dependencies]` and
//!   `[patch.crates-io]`; path-only entries are not pins.
//! - `Parse_Package_Manager` splits `pnpm@<version>+<integrity>` into its two
//!   halves; `Version_Of` strips the leading exact-pin `=` from a Cargo
//!   version.
//! - `Gitlinks` reads the recorded root gitlink with `git ls-files --stage`,
//!   the `.gitmodules` URL and branch, every checked-out submodule HEAD with
//!   `git rev-parse HEAD`, and resolves the recorded `Dependency -> Microsoft
//!   -> Dependency -> Editor` chain to the VS Code revision.
//! - MUST NOT write anything or run cargo or Node.
//!
//! ## Limits
//!
//! - A missing or unreadable target is a per-target `Err`, not a panic; the
//!   other targets are still projected.
//! - `pnpm-workspace.yaml` is scanned for the `overrides` and
//!   `packageExtensions` entries only; other YAML settings are not interpreted.
//! - The gitlink projection needs `git`; without it the gitlink target is an
//!   `Err`.

/// Relative path of the upstream Editor checkout.
pub const EDITOR: &str = "Dependency/Microsoft/Dependency/Editor";

/// The versioned entries of `[workspace.dependencies]` and `[patch.crates-io]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cargo {
	/// The versioned entries, sorted by section then name.
	pub Entries: Vec<Crate_Pin::CratePin>,
}

/// The npm package manager, Tauri CLI and Node.js pins read from the manifests.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Package {
	/// The raw `packageManager` value (`pnpm@<version>+<integrity>`).
	pub Package_Manager: Option<String>,

	/// The `@tauri-apps/cli` devDependency version.
	pub Tauri_CLI: Option<String>,

	/// The `.nvmrc` Node.js version.
	pub Node_Version: Option<String>,

	/// The `Element/Rest/package.json` `engines.node` range.
	pub Node_Engine: Option<String>,
}

/// One `overrides` entry of `pnpm-workspace.yaml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pnpm_Override {
	/// The npm package the override applies to.
	pub Name: String,

	/// The version the override forces.
	pub Version: String,
}

/// One `packageExtensions` dependency entry of `pnpm-workspace.yaml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pnpm_Extension {
	/// The npm package whose published manifest is extended.
	pub Name: String,

	/// The dependency edge the extension adds.
	pub Dependency: String,

	/// The version the extension forces for that edge.
	pub Version: String,
}

/// The pnpm workspace pins and the lockfile schema version.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pnpm {
	/// The `overrides` entries.
	pub Overrides: Vec<Pnpm_Override>,

	/// The `packageExtensions` entries.
	pub Package_Extensions: Vec<Pnpm_Extension>,

	/// The `pnpm-lock.yaml` `lockfileVersion`.
	pub Lockfile_Version: Option<String>,
}

/// One upstream `product.json` `builtInExtensions` pin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Product_Extension {
	/// The upstream extension identifier.
	pub Name: String,

	/// The pinned version.
	pub Version: String,

	/// Lowercase SHA-256 of the VSIX archive.
	pub SHA256: String,
}

/// The upstream product extension pins.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Product {
	/// The `builtInExtensions` pins.
	pub Extensions: Vec<Product_Extension>,
}

/// One gitlink: recorded SHA, checked-out HEAD and `.gitmodules` fields.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Gitlink {
	/// The submodule path relative to the Land root.
	pub Path: String,

	/// The recorded gitlink commit (root index or parent tree).
	pub Recorded: Option<String>,

	/// The checked-out submodule HEAD, when the submodule is present.
	pub Checked_Out: Option<String>,

	/// The `.gitmodules` URL for a root submodule.
	pub URL: Option<String>,

	/// The `.gitmodules` branch for a root submodule.
	pub Branch: Option<String>,
}

/// The recorded gitlinks and the chain that resolves the VS Code revision.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Gitlinks {
	/// Root gitlinks plus the nested upstream chain rows.
	pub Rows: Vec<Gitlink>,

	/// The Editor revision the recorded gitlink chain resolves to.
	pub VSCode_Revision: Option<String>,

	/// The checked-out Editor HEAD.
	pub Editor_Checked_Out: Option<String>,
}

/// The upstream Editor pins read from its `package.json`, `.nvmrc` and product.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Upstream {
	/// The upstream Editor `package.json` version.
	pub Version: Option<String>,

	/// The `nativeBuild.target` Electron version.
	pub Electron_Version: Option<String>,

	/// The `nativeBuild.msBuildId` value.
	pub Electron_MSBuild_ID: Option<String>,

	/// The upstream Editor `.nvmrc` Node.js version.
	pub Node_Version: Option<String>,

	/// The upstream Editor `packageManager` pnpm version.
	pub Pnpm_Version: Option<String>,
}

/// The one read-only projection of every pin target.
#[derive(Debug, Clone)]
pub struct DependencyProject {
	/// The Cargo crate pins.
	pub Cargo: Result<Cargo, String>,

	/// The npm/package.json pins.
	pub Package: Result<Package, String>,

	/// The pnpm workspace and lockfile pins.
	pub Pnpm: Result<Pnpm, String>,

	/// The upstream product extension pins.
	pub Product: Result<Product, String>,

	/// The recorded gitlinks and the resolved VS Code revision.
	pub Gitlinks: Result<Gitlinks, String>,

	/// The upstream Editor pins.
	pub Upstream: Result<Upstream, String>,
}

/// Read every pin target under `Root`.
pub fn Fn(Root: &Path) -> DependencyProject {
	DependencyProject {
		Cargo: Cargo_Table(Root),

		Package: Package_Table(Root),

		Pnpm: Pnpm_Table(Root),

		Product: Product_Table(Root),

		Gitlinks: Gitlink_Table(Root),

		Upstream: Upstream_Table(Root),
	}
}

fn Read(Root: &Path, Relative: &str) -> Result<String, String> {
	::ValidateModel::Repository::Read_Text(&Root.join(Relative))
}

fn Read_Value(
	Root: &Path,
	Relative: &str,
) -> Result<serde_json::Value, String> {
	::ValidateModel::Repository::Read_JSON(&Root.join(Relative))
}

/// Strip a leading exact-pin `=` from a Cargo version declaration.
pub fn Version_Of(Declared: &str) -> String {
	Declared.strip_prefix('=').unwrap_or(Declared).to_string()
}

/// Parse `pnpm@<version>+<integrity>` into its version and integrity halves.
pub fn Parse_Package_Manager(Value: &str) -> Option<(String, String)> {
	let Rest = Value.strip_prefix("pnpm@")?;

	let (Version, Integrity) = match Rest.split_once('+') {
		Some((Version, Integrity)) => (Version, Integrity),

		None => (Rest, ""),
	};

	if Version.is_empty() {
		return None;
	}

	Some((Version.to_string(), Integrity.to_string()))
}

fn Cargo_Entries(
	Manifest: &toml::Value,
	Section: Crate_Pin::Section,
) -> Vec<Crate_Pin::CratePin> {
	let Table = match Section.As_Str() {
		"workspace.dependencies" => {
			Manifest.get("workspace").and_then(|Each| Each.get("dependencies"))
		},

		"patch.crates-io" => {
			Manifest.get("patch").and_then(|Each| Each.get("crates-io"))
		},

		_ => None,
	};

	let Some(Table) = Table.and_then(toml::Value::as_table) else {
		return Vec::new();
	};

	let mut Entries: Vec<Crate_Pin::CratePin> = Vec::new();

	for (Name, Spec) in Table {
		let Version = match Spec.as_str() {
			Some(Value) => Some(Value.to_string()),

			None => {
				Spec.as_table()
					.and_then(|Table| Table.get("version"))
					.and_then(toml::Value::as_str)
					.map(str::to_string)
			},
		};

		if let Some(Version) = Version {
			Entries.push(Crate_Pin::CratePin {
				Name: Name.clone(),

				Section,

				Version: Version_Of(&Version),
			});
		}
	}

	Entries
}

fn Cargo_Table(Root: &Path) -> Result<Cargo, String> {
	let Text = Read(Root, "Cargo.toml")?;

	let Manifest: toml::Value = toml::from_str(&Text)
		.map_err(|Error| format!("Cargo.toml: {Error}"))?;

	let mut Entries = Cargo_Entries(&Manifest, Crate_Pin::Section::Workspace);

	Entries.extend(Cargo_Entries(&Manifest, Crate_Pin::Section::Patch));

	Entries.sort_by(|Left, Right| {
		Left.Section
			.As_Str()
			.cmp(Right.Section.As_Str())
			.then(Left.Name.cmp(&Right.Name))
	});

	Ok(Cargo { Entries })
}

/// The pinned Cargo crate rows projected from the root `Cargo.toml`
/// `[workspace.dependencies]` and `[patch.crates-io]` tables.
pub fn Cargo_Pins(Root: &Path) -> Result<Vec<Crate_Pin::CratePin>, String> {
	Ok(Cargo_Table(Root)?.Entries)
}

fn Package_Table(Root: &Path) -> Result<Package, String> {
	let Root_Package = Read_Value(Root, "package.json")?;

	let Package_Manager = Root_Package
		.get("packageManager")
		.and_then(serde_json::Value::as_str)
		.map(str::to_string);

	let Tauri_CLI = Root_Package
		.get("devDependencies")
		.and_then(serde_json::Value::as_object)
		.and_then(|Table| Table.get("@tauri-apps/cli"))
		.and_then(serde_json::Value::as_str)
		.map(str::to_string);

	let Node_Version =
		Read(Root, ".nvmrc").map(|Text| Text.trim().to_string())?;

	let Rest_Package = Read_Value(Root, "Element/Rest/package.json")?;

	let Node_Engine = Rest_Package
		.get("engines")
		.and_then(serde_json::Value::as_object)
		.and_then(|Table| Table.get("node"))
		.and_then(serde_json::Value::as_str)
		.map(str::to_string);

	Ok(Package {
		Package_Manager,

		Tauri_CLI,

		Node_Version: Some(Node_Version),

		Node_Engine,
	})
}

fn Quoted_Pair(Line: &str) -> Option<(String, String)> {
	let Trimmed = Line.trim();

	let Rest = Trimmed.strip_prefix('"')?;

	let End = Rest.find('"')?;

	let Name = Rest[..End].to_string();

	let After = Rest[End + 1..].trim_start();

	let After = After.strip_prefix(':')?.trim_start();

	let Value_Rest = After.strip_prefix('"')?;

	let Value_End = Value_Rest.find('"')?;

	Some((Name, Value_Rest[..Value_End].to_string()))
}

fn Quoted_Name(Line: &str) -> Option<String> {
	let Trimmed = Line.trim();

	let Rest = Trimmed.strip_prefix('"')?;

	let End = Rest.find('"')?;

	Some(Rest[..End].to_string())
}

fn Parse_Pnpm_Workspace(
	Text: &str,
) -> (Vec<Pnpm_Override>, Vec<Pnpm_Extension>) {
	let mut Overrides: Vec<Pnpm_Override> = Vec::new();

	let mut Extensions: Vec<Pnpm_Extension> = Vec::new();

	let mut Section = "";

	let mut Current: Option<String> = None;

	for Line in Text.lines() {
		if Line.trim().is_empty() || Line.trim_start().starts_with('#') {
			continue;
		}

		let Indent = Line
			.chars()
			.take_while(|Each| *Each == ' ' || *Each == '\t')
			.count();

		if Indent == 0 {
			Section = match Line.trim_end() {
				"overrides:" => "overrides",

				"packageExtensions:" => "packageExtensions",

				_ => "",
			};

			Current = None;

			continue;
		}

		match Section {
			"overrides" => {
				if Indent == 4 {
					if let Some((Name, Version)) = Quoted_Pair(Line) {
						Overrides.push(Pnpm_Override { Name, Version });
					}
				}
			},

			"packageExtensions" => {
				if Indent == 4 {
					Current = Quoted_Name(Line);
				} else if Indent == 12 {
					if let (Some(Package), Some((Dependency, Version))) =
						(Current.clone(), Quoted_Pair(Line))
					{
						Extensions.push(Pnpm_Extension {
							Name: Package,

							Dependency,

							Version,
						});
					}
				}
			},

			_ => {},
		}
	}

	(Overrides, Extensions)
}

fn Pnpm_Table(Root: &Path) -> Result<Pnpm, String> {
	let Workspace = Read(Root, "pnpm-workspace.yaml")?;

	let (Overrides, Package_Extensions) = Parse_Pnpm_Workspace(&Workspace);

	let Lockfile = Read(Root, "pnpm-lock.yaml")?;

	let Lockfile_Version = Lockfile.lines().find_map(|Line| {
		Line.trim().strip_prefix("lockfileVersion:").map(|Value| {
			Value.trim().trim_matches('\'').trim_matches('"').to_string()
		})
	});

	Ok(Pnpm { Overrides, Package_Extensions, Lockfile_Version })
}

fn Product_Table(Root: &Path) -> Result<Product, String> {
	let Document = Read_Value(Root, &format!("{EDITOR}/product.json"))?;

	let mut Extensions: Vec<Product_Extension> = Vec::new();

	let Some(Items) = Document.get("builtInExtensions") else {
		return Ok(Product { Extensions });
	};

	let Some(Items) = Items.as_array() else {
		return Err(String::from(
			"upstream product.json builtInExtensions is not an array",
		));
	};

	for Item in Items {
		let Name = Item
			.get("name")
			.and_then(serde_json::Value::as_str)
			.unwrap_or("")
			.to_string();

		let Version = Item
			.get("version")
			.and_then(serde_json::Value::as_str)
			.unwrap_or("")
			.to_string();

		let SHA256 = Item
			.get("sha256")
			.and_then(serde_json::Value::as_str)
			.unwrap_or("")
			.to_ascii_lowercase();

		Extensions.push(Product_Extension { Name, Version, SHA256 });
	}

	Ok(Product { Extensions })
}

fn Upstream_Table(Root: &Path) -> Result<Upstream, String> {
	let Package = Read_Value(Root, &format!("{EDITOR}/package.json"))?;

	let Version = Package
		.get("version")
		.and_then(serde_json::Value::as_str)
		.map(str::to_string);

	let Native = Package.get("nativeBuild");

	let Electron_Version = Native
		.and_then(|Each| Each.get("target"))
		.and_then(serde_json::Value::as_str)
		.map(str::to_string);

	let Electron_MSBuild_ID = Native
		.and_then(|Each| Each.get("msBuildId"))
		.and_then(serde_json::Value::as_str)
		.map(str::to_string);

	let Pnpm_Version = Package
		.get("packageManager")
		.and_then(serde_json::Value::as_str)
		.and_then(Parse_Package_Manager)
		.map(|(Version, _)| Version);

	let Node_Version = Read(Root, &format!("{EDITOR}/.nvmrc"))
		.map(|Text| Text.trim().to_string())?;

	Ok(Upstream {
		Version,

		Electron_Version,

		Electron_MSBuild_ID,

		Node_Version: Some(Node_Version),

		Pnpm_Version,
	})
}

fn Git_Head(Root: &Path, Relative: &str) -> Option<String> {
	let Output = Command::new("git")
		.arg("-C")
		.arg(Root.join(Relative))
		.args(["rev-parse", "HEAD"])
		.output()
		.ok()?;

	if !Output.status.success() {
		return None;
	}

	let Text = String::from_utf8_lossy(&Output.stdout).trim().to_string();

	match Text.is_empty() {
		true => None,

		false => Some(Text),
	}
}

fn Git_Link(Root: &Path, Relative: &str) -> Option<String> {
	let Output = Command::new("git")
		.arg("-C")
		.arg(Root)
		.args(["ls-files", "--stage", "--", Relative])
		.output()
		.ok()?;

	if !Output.status.success() {
		return None;
	}

	let Text = String::from_utf8_lossy(&Output.stdout);

	for Line in Text.lines() {
		let Parts: Vec<&str> = Line.split_whitespace().collect();

		if Parts.len() >= 3 && Parts[0] == "160000" && Parts[2] == "0" {
			return Some(Parts[1].to_string());
		}
	}

	None
}

fn Git_Tree_Link(Repo: &Path, Commit: &str, Name: &str) -> Option<String> {
	let Output = Command::new("git")
		.arg("-C")
		.arg(Repo)
		.args(["ls-tree", Commit, Name])
		.output()
		.ok()?;

	if !Output.status.success() {
		return None;
	}

	let Text = String::from_utf8_lossy(&Output.stdout);

	for Line in Text.lines() {
		let Parts: Vec<&str> = Line.split_whitespace().collect();

		if Parts.len() >= 3 && Parts[0] == "160000" {
			return Some(Parts[2].to_string());
		}
	}

	None
}

fn Flush_Gitmodule(
	Name: &str,
	Path: &str,
	URL: &str,
	Branch: &str,
	Out: &mut BBTreeMap<String, (String, String, String)>,
) {
	if !Path.is_empty() {
		Out.insert(
			Path.to_string(),
			(URL.to_string(), Branch.to_string(), Name.to_string()),
		);
	}
}

fn Parse_Gitmodules(Text: &str) -> BBTreeMap<String, (String, String, String)> {
	let mut Out: BBTreeMap<String, (String, String, String)> = BBTreeMap::new();

	let mut Name = String::new();

	let mut Path = String::new();

	let mut URL = String::new();

	let mut Branch = String::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		if Trimmed.is_empty()
			|| Trimmed.starts_with('#')
			|| Trimmed.starts_with(';')
		{
			continue;
		}

		if let Some(Rest) = Trimmed.strip_prefix("[submodule ") {
			Flush_Gitmodule(&Name, &Path, &URL, &Branch, &mut Out);

			Name =
				Rest.trim_end_matches(']').trim().trim_matches('"').to_string();

			Path.clear();

			URL.clear();

			Branch.clear();

			continue;
		}

		if let Some((Key, Value)) = Trimmed.split_once('=') {
			let Value = Value.trim().to_string();

			match Key.trim() {
				"path" => Path = Value,

				"url" => URL = Value,

				"branch" => Branch = Value,

				_ => {},
			}
		}
	}

	Flush_Gitmodule(&Name, &Path, &URL, &Branch, &mut Out);

	Out
}

fn Gitlink_Table(Root: &Path) -> Result<Gitlinks, String> {
	let Modules = Read(Root, ".gitmodules")?;

	let Parsed = Parse_Gitmodules(&Modules);

	let mut Rows: Vec<Gitlink> = Vec::new();

	let mut Dependency_Recorded: Option<String> = None;

	for (Path, (URL, Branch, _Name)) in &Parsed {
		let Recorded = Git_Link(Root, Path);

		if Path.as_str() == "Dependency" {
			Dependency_Recorded = Recorded.clone();
		}

		Rows.push(Gitlink {
			Path: Path.to_string(),

			Recorded,

			Checked_Out: Git_Head(Root, Path),

			URL: Some(URL.to_string()),

			Branch: Some(Branch.to_string()),
		});
	}

	let Dependency_Repo = Root.join("Dependency");

	let Microsoft_Repo = Dependency_Repo.join("Microsoft");

	let Nested_Dependency_Repo = Microsoft_Repo.join("Dependency");

	let Microsoft_Recorded = Dependency_Recorded
		.as_deref()
		.and_then(|Each| Git_Tree_Link(&Dependency_Repo, Each, "Microsoft"));

	let Nested_Dependency_Recorded = Microsoft_Recorded
		.as_deref()
		.and_then(|Each| Git_Tree_Link(&Microsoft_Repo, Each, "Dependency"));

	let Editor_Recorded =
		Nested_Dependency_Recorded.as_deref().and_then(|Each| {
			Git_Tree_Link(&Nested_Dependency_Repo, Each, "Editor")
		});

	Rows.push(Gitlink {
		Path: String::from("Dependency/Microsoft"),

		Recorded: Microsoft_Recorded,

		Checked_Out: Git_Head(Root, "Dependency/Microsoft"),

		URL: None,

		Branch: None,
	});

	Rows.push(Gitlink {
		Path: String::from("Dependency/Microsoft/Dependency"),

		Recorded: Nested_Dependency_Recorded,

		Checked_Out: Git_Head(Root, "Dependency/Microsoft/Dependency"),

		URL: None,

		Branch: None,
	});

	Rows.push(Gitlink {
		Path: String::from("Dependency/Microsoft/Dependency/Editor"),

		Recorded: Editor_Recorded.clone(),

		Checked_Out: Git_Head(Root, "Dependency/Microsoft/Dependency/Editor"),

		URL: None,

		Branch: None,
	});

	Ok(Gitlinks {
		Rows,

		VSCode_Revision: Editor_Recorded,

		Editor_Checked_Out: Git_Head(
			Root,
			"Dependency/Microsoft/Dependency/Editor",
		),
	})
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn an_exact_pin_is_stripped() {
		assert_eq!(Version_Of("=2.13.1"), "2.13.1");

		assert_eq!(Version_Of("1.0.105"), "1.0.105");
	}

	#[test]
	fn a_package_manager_is_split() {
		assert_eq!(
			Parse_Package_Manager("pnpm@12.30.1+sha512.abc"),
			Some((String::from("12.30.1"), String::from("sha512.abc")))
		);

		assert_eq!(Parse_Package_Manager("npm@10.0.0"), None);
	}

	#[test]
	fn the_pnpm_workspace_pins_are_read() {
		let Text = "overrides:\n    \"@emmetio/stream-reader-utils\": \"0.1.0\"\n    \"@azure/msal-node-extensions@5.3.2>keytar\": \"file:Dependency/Microsoft/Dependency/Editor/extensions/microsoft-authentication/packageMocks/keytar\"\npackageExtensions:\n    \"@vscode/extension-telemetry\":\n        dependencies:\n            \"@microsoft/applicationinsights-common\": \"3.4.8\"\n";

		let (Overrides, Extensions) = Parse_Pnpm_Workspace(Text);

		assert_eq!(Overrides.len(), 2);

		assert_eq!(Overrides[0].Version, "0.1.0");

		assert_eq!(
			Overrides[1].Name,
			"@azure/msal-node-extensions@5.3.2>keytar"
		);

		assert_eq!(
			Overrides[1].Version,
			"file:Dependency/Microsoft/Dependency/Editor/extensions/microsoft-authentication/packageMocks/keytar"
		);

		assert_eq!(Extensions.len(), 1);

		assert_eq!(
			Extensions[0].Dependency,
			"@microsoft/applicationinsights-common"
		);
	}
}

/// Canonical DependencyCargo Container kind (`Body = Cargo`).
Carrier::Define_Container_Kind!(
	CargoKind,
	"DependencyCargo",
	Cargo,
	Columns = ["Entries"]
);
/// Canonical Container row for one Cargo.
pub type CargoContainer = Carrier::Row<CargoKind>;

impl Cargo {
	/// Wraps this Cargo row as one canonical Container row.
	pub fn As_Container(&self) -> CargoContainer {
		CargoContainer::From_Body(String::from("DependencyCargo"), self.clone())
	}
}

/// Canonical DependencyPackage Container kind (`Body = Package`).
Carrier::Define_Container_Kind!(
	PackageKind,
	"DependencyPackage",
	Package,
	Columns = ["Package_Manager", "Tauri_CLI", "Node_Version", "Node_Engine"]
);
/// Canonical Container row for one Package.
pub type PackageContainer = Carrier::Row<PackageKind>;

impl Package {
	/// Wraps this Package row as one canonical Container row.
	pub fn As_Container(&self) -> PackageContainer {
		PackageContainer::From_Body(
			String::from("DependencyPackage"),
			self.clone(),
		)
	}
}

/// Validates one Pnpm_Override row: Name is required.
pub fn Validate_Pnpm_Override(Body: &Pnpm_Override) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("DependencyPnpm_Override: Name is required"));
	}

	Ok(())
}

/// Canonical DependencyPnpm_Override Container kind (`Body = Pnpm_Override`).
Carrier::Define_Container_Kind!(
	Pnpm_OverrideKind,
	"DependencyPnpm_Override",
	Pnpm_Override,
	Columns = ["Name", "Version"],
	Validate = Validate_Pnpm_Override
);
/// Canonical Container row for one Pnpm_Override.
pub type Pnpm_OverrideContainer = Carrier::Row<Pnpm_OverrideKind>;

impl Pnpm_Override {
	/// Wraps this Pnpm_Override row as one canonical Container row.
	pub fn As_Container(&self) -> Pnpm_OverrideContainer {
		Pnpm_OverrideContainer::From_Body(
			format!("DependencyPnpm_Override:{}", self.Name),
			self.clone(),
		)
	}
}

/// Validates one Pnpm_Extension row: Name is required.
pub fn Validate_Pnpm_Extension(Body: &Pnpm_Extension) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("DependencyPnpm_Extension: Name is required"));
	}

	Ok(())
}

/// Canonical DependencyPnpm_Extension Container kind (`Body = Pnpm_Extension`).
Carrier::Define_Container_Kind!(
	Pnpm_ExtensionKind,
	"DependencyPnpm_Extension",
	Pnpm_Extension,
	Columns = ["Name", "Dependency", "Version"],
	Validate = Validate_Pnpm_Extension
);
/// Canonical Container row for one Pnpm_Extension.
pub type Pnpm_ExtensionContainer = Carrier::Row<Pnpm_ExtensionKind>;

impl Pnpm_Extension {
	/// Wraps this Pnpm_Extension row as one canonical Container row.
	pub fn As_Container(&self) -> Pnpm_ExtensionContainer {
		Pnpm_ExtensionContainer::From_Body(
			format!("DependencyPnpm_Extension:{}", self.Name),
			self.clone(),
		)
	}
}

/// Canonical DependencyPnpm Container kind (`Body = Pnpm`).
Carrier::Define_Container_Kind!(
	PnpmKind,
	"DependencyPnpm",
	Pnpm,
	Columns = ["Overrides", "Package_Extensions", "Lockfile_Version"]
);
/// Canonical Container row for one Pnpm.
pub type PnpmContainer = Carrier::Row<PnpmKind>;

impl Pnpm {
	/// Wraps this Pnpm row as one canonical Container row.
	pub fn As_Container(&self) -> PnpmContainer {
		PnpmContainer::From_Body(String::from("DependencyPnpm"), self.clone())
	}
}

/// Validates one Product_Extension row: Name is required.
pub fn Validate_Product_Extension(
	Body: &Product_Extension,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"DependencyProduct_Extension: Name is required",
		));
	}

	Ok(())
}

/// Canonical DependencyProduct_Extension Container kind (`Body =
/// Product_Extension`).
Carrier::Define_Container_Kind!(
	Product_ExtensionKind,
	"DependencyProduct_Extension",
	Product_Extension,
	Columns = ["Name", "Version", "SHA256"],
	Validate = Validate_Product_Extension
);
/// Canonical Container row for one Product_Extension.
pub type Product_ExtensionContainer = Carrier::Row<Product_ExtensionKind>;

impl Product_Extension {
	/// Wraps this Product_Extension row as one canonical Container row.
	pub fn As_Container(&self) -> Product_ExtensionContainer {
		Product_ExtensionContainer::From_Body(
			format!("DependencyProduct_Extension:{}", self.Name),
			self.clone(),
		)
	}
}

/// Canonical DependencyProduct Container kind (`Body = Product`).
Carrier::Define_Container_Kind!(
	ProductKind,
	"DependencyProduct",
	Product,
	Columns = ["Extensions"]
);
/// Canonical Container row for one Product.
pub type ProductContainer = Carrier::Row<ProductKind>;

impl Product {
	/// Wraps this Product row as one canonical Container row.
	pub fn As_Container(&self) -> ProductContainer {
		ProductContainer::From_Body(
			String::from("DependencyProduct"),
			self.clone(),
		)
	}
}

/// Validates one Gitlink row: Path is required.
pub fn Validate_Gitlink(Body: &Gitlink) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from("DependencyGitlink: Path is required"));
	}

	Ok(())
}

/// Canonical DependencyGitlink Container kind (`Body = Gitlink`).
Carrier::Define_Container_Kind!(
	GitlinkKind,
	"DependencyGitlink",
	Gitlink,
	Columns = ["Path", "Recorded", "Checked_Out", "URL", "Branch"],
	Validate = Validate_Gitlink
);
/// Canonical Container row for one Gitlink.
pub type GitlinkContainer = Carrier::Row<GitlinkKind>;

impl Gitlink {
	/// Wraps this Gitlink row as one canonical Container row.
	pub fn As_Container(&self) -> GitlinkContainer {
		GitlinkContainer::From_Body(
			format!("DependencyGitlink:{}", self.Path),
			self.clone(),
		)
	}
}

/// Canonical DependencyGitlinks Container kind (`Body = Gitlinks`).
Carrier::Define_Container_Kind!(
	GitlinksKind,
	"DependencyGitlinks",
	Gitlinks,
	Columns = ["Rows", "VSCode_Revision", "Editor_Checked_Out"]
);
/// Canonical Container row for one Gitlinks.
pub type GitlinksContainer = Carrier::Row<GitlinksKind>;

impl Gitlinks {
	/// Wraps this Gitlinks row as one canonical Container row.
	pub fn As_Container(&self) -> GitlinksContainer {
		GitlinksContainer::From_Body(
			String::from("DependencyGitlinks"),
			self.clone(),
		)
	}
}

/// Canonical DependencyUpstream Container kind (`Body = Upstream`).
Carrier::Define_Container_Kind!(
	UpstreamKind,
	"DependencyUpstream",
	Upstream,
	Columns = [
		"Version",
		"Electron_Version",
		"Electron_MSBuild_ID",
		"Node_Version",
		"Pnpm_Version"
	]
);
/// Canonical Container row for one Upstream.
pub type UpstreamContainer = Carrier::Row<UpstreamKind>;

impl Upstream {
	/// Wraps this Upstream row as one canonical Container row.
	pub fn As_Container(&self) -> UpstreamContainer {
		UpstreamContainer::From_Body(
			String::from("DependencyUpstream"),
			self.clone(),
		)
	}
}

/// Canonical DependencyDependencyProject Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	DependencyProjectKind,
	"DependencyDependencyProject",
	DependencyProject,
	Columns = ["Cargo", "Package", "Pnpm", "Product", "Gitlinks", "Upstream"]
);
/// Canonical Container row for one DependencyProject.
pub type DependencyProjectContainer = Carrier::Row<DependencyProjectKind>;

impl DependencyProject {
	/// Wraps this DependencyProject row as one canonical Container row.
	pub fn As_Container(&self) -> DependencyProjectContainer {
		DependencyProjectContainer::From_Body(
			String::from("DependencyDependencyProject"),
			self.clone(),
		)
	}
}

use std::{path::Path, process::Command};

use bbtree::unsync::BBTreeMap;

use crate::Crate_Pin;
