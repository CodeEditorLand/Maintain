//! # Documentation::Render::Crate: per-crate semantic source digests and target-dir cache
//!
//! ## Contract
//!
//! - `Target { Name, Kind, Root }`: one documented crate target of an Element
//!   package (`Lib` or `Bin`), with its crate name (rustdoc output directory),
//!   kind, root source file relative to the Element directory, and cargo
//!   target-selection flags (`--lib`, `--bin <name>`).
//! - `Targets(Directory) -> ErrorResultType<Vec<Target>>`: the crate targets of
//!   one Element's `Cargo.toml`: explicit `[lib]` and `[[bin]]` entries plus
//!   Cargo's default `src/lib.rs`, `src/main.rs` and `src/bin/*` discovery when
//!   autobins are enabled; sorted by name.
//! - `Digest(LandRoot, Element, Crate, Active, Library_Digest) ->
//!   ErrorResultType<String>`: semantic source digest of one crate: workspace
//!   `Cargo.toml`, `Cargo.lock`, `.cargo/config.toml` and
//!   `rust-toolchain.toml`; the Element `Cargo.toml`; every file below the
//!   crate's source root through `Hosted::Walk` and
//!   `Hosted::Certificate::DigestRow`; the active rustdoc version; and, for a
//!   binary, the package library's digest. Folded through
//!   `Hosted::Digest::Certificate_Rows`.
//! - `Manager(Element)`: the shared `Hosted::Cache::Manager` rooted inside the
//!   Element's own `Documentation/Rust/debug/doc-cache` target-dir, so the
//!   intentional per-Element target-dir split is preserved and no cache root is
//!   shared across Elements.
//! - `Identity(Element, Crate, Active, Input_Digest)`: the
//!   `Hosted::Stage::Cache::Identity` for one crate, keyed by tree and crate
//!   name, generator identity, crate source digest, and a configuration digest
//!   over stage/tree/crate/kind/rustdoc version.
//! - `Outputs(LandRoot, Element, Crate)`: the crate's owned doc directory rows
//!   (`doc/<crate>`, `doc/src/<crate>` and a top-level `doc/<crate>.json`) as
//!   `Hosted::Stage::Cache::Output`.
//! - `Shared_Identity(Element, Active)` / `Shared_Outputs(LandRoot, Element)`:
//!   the tree's shared rustdoc files (`crates.js`, `help.html`, `index.html`,
//!   `search-index.js`, `search-index.json`, `settings.html`, `src-files.js`,
//!   `search.index`, `static.files`, `trait.impl`, `type.impl`).
//! - `Existing_Outputs(LandRoot, Element, Entry_Name, Targets)`: the existing
//!   owned doc-tree output paths (`At`) for one crate or shared entry without
//!   hashing, shared by `Outputs`/`Shared_Outputs` and GC marker validation.
//! - `Probe` / `Record`: `Hosted::Stage::Cache::Probe_Restore` over the crate's
//!   content-addressed directory objects; a hit or verified restore reuses the
//!   crate's pages without running cargo, and a miss re-renders only that crate
//!   with cargo target selection.
//! - `Run(LandRoot, Element, Active, Execute)`: the incremental pass: probe
//!   every crate and the shared output set; clean only missed crates and render
//!   them with `--lib` / `--bin <name>`; clean the whole `doc/` tree and render
//!   every target on a cold cache, a shared-output miss, or a removed / renamed
//!   crate target; verify rustdoc merged shared crate metadata after a partial
//!   render (every crate name present in `crates.js`) and fall back to a full
//!   render when it did not; write `_headers` through `Header::Fn`; record each
//!   rendered crate and the shared output set; synchronize each rendered
//!   crate's item index through `Render::Item::Sync`.
//! - `Fn(LandRoot, Element)`: `Run` with `Active::Fn` and
//!   `Runtime::Command::Run` as the cargo executor.
//! - `MUST` keep every cache marker, item index and object inside the tree's
//!   own `Documentation/Rust/debug` directory (gitignored, never published).
//! - `MUST NOT` share one target-dir or cache root across Elements.
//!
//! ## Limits
//!
//! - Rustdoc renders a crate as one unit: a changed crate re-renders all of its
//!   item pages through cargo; unchanged crates are not handed to rustdoc at
//!   all. Per-item page reuse and semantic change accounting live in
//!   `Render::Item`.
//! - Dependency crate source changes outside the Element are not folded into
//!   the crate digest (the tree-level `Input` has the same limit); the Element
//!   `Cargo.toml`, workspace manifests and lockfile are folded in.
//! - A partial crate render relies on rustdoc's own merge of shared files
//!   (`crates.js`, `src-files.js`, `search.index`); the shared-output
//!   completeness check falls back to a full clean + all-target render when a
//!   crate name is missing from the merged metadata.
//! - The per-tree content-addressed object store mirrors the tree's own doc
//!   output under the gitignored `Documentation/Rust/debug/doc-cache`; its size
//!   is bounded by that tree's doc directories, so the manager disables entry,
//!   byte and age eviction for this dedicated root.

/// Semantic generator identity of the per-crate rustdoc stage; bump when
/// crate rendering semantics change (never on an unrelated package-version
/// bump).
pub const Generator: &str = "Maintain.Documentation.Crate@1";

/// Shared metadata marker suffix below `<tree>.`; contains a dot so it can
/// never collide with a crate target name (crate target names have no dots).
pub(crate) const Shared_Suffix: &str = "shared.metadata";

/// Kind of one documented crate target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
	/// Library target (`cargo doc --lib`).
	Lib,

	/// Binary target (`cargo doc --bin <name>`).
	Bin,
}

/// One documented crate target of an Element package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
	/// Crate name as rustdoc spells its output directory.
	pub Name: String,

	/// Library or binary target.
	pub Kind: Kind,

	/// Root source file, forward-slashed relative to the Element directory.
	pub Root: String,
}

impl Target {
	/// The cargo target-selection flags for this crate.
	pub fn Flags(&self) -> Vec<String> {
		match self.Kind {
			Kind::Lib => vec!["--lib".to_string()],

			Kind::Bin => vec!["--bin".to_string(), self.Name.clone()],
		}
	}

	/// The crate source root directory relative to the Element directory.
	pub fn Source_Root(&self) -> String {
		match self.Root.rsplit_once('/') {
			Some((Directory, _)) => Directory.to_string(),

			None => ".".to_string(),
		}
	}
}

const SKIP_TOP: &[&str] = &[
	"Documentation",
	"Test",
	"tests",
	"Target",
	"target",
	"node_modules",
	".git",
	".github",
	"bin",
	"obj",
	"dist",
	"out",
];

const SKIP_NESTED: &[&str] =
	&["Target", "target", "node_modules", ".git", ".github", "dist", "out"];

const SHARED_DIRECTORIES: &[&str] =
	&["src", "static.files", "search.index", "trait.impl", "type.impl"];

const SHARED_FILES: &[&str] = &[
	"crates.js",
	"help.html",
	"index.html",
	"search-index.js",
	"search-index.json",
	"settings.html",
	"src-files.js",
];

/// The crate targets of one Element package.
pub fn Targets(Directory: &Path) -> ErrorResultType<Vec<Target>> {
	let Manifest = Directory.join("Cargo.toml");

	// TypeScript-only Elements (no Cargo.toml) have no Rust crates to document.
	if !Manifest.is_file() {
		return Ok(Vec::new());
	}

	let Text = Hosted::File::Read::Fn(&Manifest).map_err(|Why| {
		RuntimeErrorEnum::Refused(format!(
			"documentation: {}: {}",
			Manifest.display(),
			Why
		))
	})?;

	let Value: toml::Value = toml::from_str(&Text).map_err(|Why| {
		RuntimeErrorEnum::Refused(format!(
			"documentation: {}: {}",
			Manifest.display(),
			Why
		))
	})?;

	let Package = Value.get("package").and_then(|Each| Each.as_table());

	let Package_Name = Package
		.and_then(|Each| Each.get("name"))
		.and_then(|Each| Each.as_str())
		.unwrap_or("crate")
		.to_string();

	let Default_Name = Package_Name.replace('-', "_");

	let Autobins = Package
		.and_then(|Each| Each.get("autobins"))
		.and_then(|Each| Each.as_bool())
		.unwrap_or(true);

	let mut Out: Vec<Target> = Vec::new();

	match Value.get("lib").and_then(|Each| Each.as_table()) {
		Some(Table) => {
			let Name = Table
				.get("name")
				.and_then(|Each| Each.as_str())
				.unwrap_or(Default_Name.as_str())
				.to_string();

			let Root = Table
				.get("path")
				.and_then(|Each| Each.as_str())
				.unwrap_or("src/lib.rs")
				.replace('\\', "/");

			Out.push(Target { Name, Kind: Kind::Lib, Root });
		},

		None => {
			if Directory.join("src/lib.rs").is_file() {
				Out.push(Target {
					Name: Default_Name.clone(),

					Kind: Kind::Lib,

					Root: "src/lib.rs".to_string(),
				});
			}
		},
	}

	if let Some(Array) = Value.get("bin").and_then(|Each| Each.as_array()) {
		for Entry in Array {
			let Some(Table) = Entry.as_table() else {
				continue;
			};

			let Some(Name) = Table
				.get("name")
				.and_then(|Each| Each.as_str())
				.map(str::to_string)
			else {
				continue;
			};

			let Root = match Table.get("path").and_then(|Each| Each.as_str()) {
				Some(Path) => Path.replace('\\', "/"),

				None => {
					let Candidate = format!("src/bin/{Name}.rs");

					if Directory.join(&Candidate).is_file() {
						Candidate
					} else if Name == Package_Name
						&& Directory.join("src/main.rs").is_file()
					{
						"src/main.rs".to_string()
					} else {
						Candidate
					}
				},
			};

			if !Out
				.iter()
				.any(|Each| Each.Kind == Kind::Bin && Each.Name == Name)
			{
				Out.push(Target { Name, Kind: Kind::Bin, Root });
			}
		}
	}

	if Autobins {
		if Directory.join("src/main.rs").is_file()
			&& !Out
				.iter()
				.any(|Each| Each.Kind == Kind::Bin && Each.Name == Package_Name)
		{
			Out.push(Target {
				Name: Package_Name.clone(),

				Kind: Kind::Bin,

				Root: "src/main.rs".to_string(),
			});
		}

		let Bin_Directory = Directory.join("src/bin");

		if Bin_Directory.is_dir() {
			for Entry in Hosted::Walk::Entries::Fn(&Bin_Directory) {
				let Some(File_Name) =
					Entry.file_name().and_then(|Each| Each.to_str())
				else {
					continue;
				};

				let Candidate = if Entry.is_file() && File_Name.ends_with(".rs")
				{
					Some((
						File_Name.trim_end_matches(".rs").to_string(),
						format!("src/bin/{File_Name}"),
					))
				} else if Entry.is_dir() && Entry.join("main.rs").is_file() {
					Some((
						File_Name.to_string(),
						format!("src/bin/{File_Name}/main.rs"),
					))
				} else {
					None
				};

				if let Some((Name, Root)) = Candidate {
					if !Out
						.iter()
						.any(|Each| Each.Kind == Kind::Bin && Each.Name == Name)
					{
						Out.push(Target { Name, Kind: Kind::Bin, Root });
					}
				}
			}
		}
	}

	Out.sort_by(|A, B| A.Name.cmp(&B.Name).then_with(|| A.Root.cmp(&B.Root)));

	Ok(Out)
}

/// Semantic source digest of one crate target.
pub fn Digest(
	LandRoot: &Path,
	Element: &DocumentationScope,
	Crate: &Target,
	Active: &str,
	Library_Digest: &str,
) -> ErrorResultType<String> {
	let mut Rows: Vec<Hosted::Certificate::DigestRow> = Vec::new();

	for Relative in [
		"Cargo.toml",
		"Cargo.lock",
		".cargo/config.toml",
		"rust-toolchain.toml",
	] {
		let At = LandRoot.join(Relative);

		if At.is_file() {
			let mut Row =
				Hosted::Certificate::DigestRow::From_File(LandRoot, Relative)
					.map_err(|Why| {
					RuntimeErrorEnum::IO(std::io::Error::other(Why))
				})?;

			Row.Path = format!("workspace/{Relative}");

			Rows.push(Row);
		}
	}

	{
		let mut Row = Hosted::Certificate::DigestRow::From_File(
			&Element.Directory,
			"Cargo.toml",
		)
		.map_err(|Why| RuntimeErrorEnum::IO(std::io::Error::other(Why)))?;

		Row.Path = format!("element/{}/Cargo.toml", Element.Name);

		Rows.push(Row);
	}

	let Source_Root = Crate.Source_Root();

	let Root = Element.Directory.join(&Source_Root);

	if Root.is_dir() {
		let Skip = match Source_Root.as_str() {
			"." => SKIP_TOP,

			_ => SKIP_NESTED,
		};

		for File in Hosted::Walk::FilesAnySkipping::Fn(&Root, &[], Skip) {
			let Relative =
				File.strip_prefix(&Element.Directory).map_err(|Why| {
					RuntimeErrorEnum::Refused(format!(
						"documentation: {}: {}",
						File.display(),
						Why
					))
				})?;

			let Parts: Vec<String> = Relative
				.components()
				.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
				.collect();

			let Relative = Parts.join("/");

			let mut Row = Hosted::Certificate::DigestRow::From_File(
				&Element.Directory,
				&Relative,
			)
			.map_err(|Why| RuntimeErrorEnum::IO(std::io::Error::other(Why)))?;

			Row.Path = format!("crate/{}/{}", Element.Name, Relative);

			Rows.push(Row);
		}
	}

	if Crate.Kind == Kind::Bin && !Library_Digest.is_empty() {
		Rows.push(Hosted::Certificate::DigestRow::From_Text(
			&format!("crate/{}/library", Element.Name),
			Library_Digest,
		));
	}

	Rows.push(Hosted::Certificate::DigestRow::From_Text(
		&format!("crate/{}/rustdoc", Element.Name),
		Active,
	));

	Ok(Hosted::Digest::Certificate_Rows::Fn(&Rows))
}

/// The per-Element target-dir cache manager.
pub fn Manager(
	Element: &DocumentationScope,
) -> Hosted::Cache::Manager::Manager {
	let mut Limits =
		Hosted::Cache::Layout::Limits(Hosted::Cache::Layout::Kind::Stage);

	// This root is dedicated to one Element's rustdoc output: its objects and
	// entries are bounded by that tree's own doc directories, so entry, byte
	// and age caps are disabled to keep a tree from evicting its own current
	// crate, shared or item entries.
	Limits.Max_Entries = 0;

	Limits.Max_Bytes = None;

	Limits.Max_Age = None;

	Hosted::Cache::Manager::Manager::New(
		Element.Directory.join(Tree::Path).join("debug").join("doc-cache"),
		Hosted::Cache::Policy::CachePolicyRow::Persistent().With_Limits(Limits),
	)
}

/// Content address of one crate's rendered doc output.
pub fn Identity(
	Element: &DocumentationScope,
	Crate: &Target,
	Active: &str,
	Input_Digest: &str,
) -> Hosted::Stage::Cache::Identity {
	let Kind_Name = match Crate.Kind {
		Kind::Lib => "lib",

		Kind::Bin => "bin",
	};

	let Configuration =
		::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
			("stage", "maintain-documentation-crate"),
			("tree", Element.Name.as_str()),
			("crate", Crate.Name.as_str()),
			("kind", Kind_Name),
			("rustdoc", Active),
		]);

	Hosted::Stage::Cache::Identity::New(
		"maintain-documentation-crate",
		&format!("{}.{}", Element.Name, Crate.Name),
		Generator,
	)
	.With_Input(Input_Digest)
	.With_Configuration(&Configuration)
}

/// Content address of one tree's shared rustdoc files.
pub fn Shared_Identity(
	Element: &DocumentationScope,
	Active: &str,
) -> Hosted::Stage::Cache::Identity {
	let Input = Hosted::Digest::Parts::Fn(&[
		"documentation-shared/1",
		Element.Name.as_str(),
	]);

	let Configuration =
		::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
			("stage", "maintain-documentation-shared"),
			("tree", Element.Name.as_str()),
			("rustdoc", Active),
		]);

	Hosted::Stage::Cache::Identity::New(
		"maintain-documentation-crate",
		&format!("{}.{}", Element.Name, Shared_Suffix),
		Generator,
	)
	.With_Input(&Input)
	.With_Configuration(&Configuration)
}

/// Existing owned doc-tree outputs of one crate target as `(At, path)` pairs.
fn Crate_Paths(
	LandRoot: &Path,

	Element: &DocumentationScope,

	Crate: &Target,
) -> Vec<(String, PathBuf)> {
	let Doc = Element.Directory.join(Tree::Path).join("doc");

	let Prefix = Element_Prefix(LandRoot, Element);

	let mut Out: Vec<(String, PathBuf)> = Vec::new();

	for Relative in [Crate.Name.clone(), format!("src/{}", Crate.Name)] {
		let At = Doc.join(&Relative);

		if At.is_dir() {
			Out.push((
				format!("{}/{}/doc/{}", Prefix, Tree::Path, Relative),
				At,
			));
		}
	}

	let Crate_Json = format!("{}.json", Crate.Name);

	let Json_At = Doc.join(&Crate_Json);

	if Json_At.is_file() {
		Out.push((
			format!("{}/{}/doc/{}", Prefix, Tree::Path, Crate_Json),
			Json_At,
		));
	}

	Out
}

/// Existing shared rustdoc outputs of one tree as `(At, path)` pairs.
fn Shared_Paths(
	LandRoot: &Path,

	Element: &DocumentationScope,
) -> Vec<(String, PathBuf)> {
	let Doc = Element.Directory.join(Tree::Path).join("doc");

	let Prefix = Element_Prefix(LandRoot, Element);

	let mut Out: Vec<(String, PathBuf)> = Vec::new();

	for Name in SHARED_FILES {
		let At = Doc.join(Name);

		if At.is_file() {
			Out.push((format!("{}/{}/doc/{}", Prefix, Tree::Path, Name), At));
		}
	}

	for Name in SHARED_DIRECTORIES {
		let At = Doc.join(Name);

		if At.is_dir() {
			Out.push((format!("{}/{}/doc/{}", Prefix, Tree::Path, Name), At));
		}
	}

	Out
}

/// Hash existing owned output paths into stage-cache output rows.
fn Digest_Paths(
	Paths: Vec<(String, PathBuf)>,
) -> Vec<Hosted::Stage::Cache::Output> {
	Paths
		.into_iter()
		.filter_map(|(At, Path)| {
			let Digest = if Path.is_dir() {
				Hosted::Digest::Tree::Directory(&Path)
					.ok()
					.map(|(Digest, _)| Digest)
			} else {
				Hosted::Digest::File::Fn(&Path).ok()
			};

			Digest.map(|Digest| Hosted::Stage::Cache::Output { At, Digest })
		})
		.collect()
}

/// One crate's owned doc directory rows.
pub fn Outputs(
	LandRoot: &Path,

	Element: &DocumentationScope,

	Crate: &Target,
) -> Vec<Hosted::Stage::Cache::Output> {
	Digest_Paths(Crate_Paths(LandRoot, Element, Crate))
}

/// One tree's shared rustdoc output rows.
pub fn Shared_Outputs(
	LandRoot: &Path,

	Element: &DocumentationScope,
) -> Vec<Hosted::Stage::Cache::Output> {
	Digest_Paths(Shared_Paths(LandRoot, Element))
}

/// Existing owned doc-tree output paths (`At`) for one crate or shared entry,
/// without hashing, so GC can require markers to list every current output.
pub(crate) fn Existing_Outputs(
	LandRoot: &Path,

	Element: &DocumentationScope,

	Entry_Name: &str,

	Targets: &[Target],
) -> Vec<String> {
	let Some(Suffix) = Entry_Name.strip_prefix(&format!("{}.", Element.Name))
	else {
		return Vec::new();
	};

	if Suffix == Shared_Suffix {
		return Shared_Paths(LandRoot, Element)
			.into_iter()
			.map(|(At, _)| At)
			.collect();
	}

	match Targets.iter().find(|Crate| Crate.Name == Suffix) {
		Some(Crate) => {
			Crate_Paths(LandRoot, Element, Crate)
				.into_iter()
				.map(|(At, _)| At)
				.collect()
		},

		None => Vec::new(),
	}
}

/// Result of probing one crate's target-dir cache.
pub enum Decision {
	/// The crate's recorded output is current (directly or after restore).
	Hit,

	/// The crate must be rendered; the reason explains the miss.
	Miss(Hosted::Stage::Why_Rebuilt),
}

/// Probe one crate's cache and restore verified outputs when missing.
pub fn Probe(
	Manager: &Hosted::Cache::Manager::Manager,
	LandRoot: &Path,
	Element: &DocumentationScope,
	Crate: &Target,
	Active: &str,
	Input_Digest: &str,
) -> Decision {
	let Identity = Identity(Element, Crate, Active, Input_Digest);

	let Outcome = Hosted::Stage::Cache::Probe_Restore(
		Manager,
		LandRoot,
		&Identity,
		|Outputs| Hosted::Stage::Cache::Outputs_Current_At(LandRoot, Outputs),
	);

	match Outcome {
		Hosted::Stage::Cache::Probe::Hit(_) => Decision::Hit,

		Hosted::Stage::Cache::Probe::Miss { Why, .. } => Decision::Miss(Why),
	}
}

/// Record one rendered crate's verified doc directories in the target-dir
/// cache.
pub fn Record(
	Manager: &Hosted::Cache::Manager::Manager,
	LandRoot: &Path,
	Element: &DocumentationScope,
	Crate: &Target,
	Active: &str,
	Input_Digest: &str,
) -> bool {
	let Outputs = Outputs(LandRoot, Element, Crate);

	if Outputs.is_empty() {
		return false;
	}

	let Identity = Identity(Element, Crate, Active, Input_Digest);

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Stage =
		format!("Maintain.Documentation.Crate.{}.{}", Element.Name, Crate.Name);

	let Marker = Hosted::Stage::Cache::Marker::New(
		&Stage,
		&Identity,
		&Output_Digest,
		Outputs,
	);

	Hosted::Stage::Cache::Record(Manager, LandRoot, &Identity, &Marker)
}

pub(crate) fn Element_Prefix(
	LandRoot: &Path,
	Element: &DocumentationScope,
) -> String {
	let Relative = match Element.Directory.strip_prefix(LandRoot) {
		Ok(Relative) => Relative.to_path_buf(),

		Err(_) => std::path::PathBuf::from("Element").join(&Element.Name),
	};

	let Parts: Vec<String> = Relative
		.components()
		.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
		.collect();

	Parts.join("/")
}

/// Whether `At` is one of the doc-tree outputs owned by the crate or shared
/// stage named by `Entry_Name` (`<tree>.<crate>` or `<tree>.shared.metadata`).
pub(crate) fn Output_Owned(
	LandRoot: &Path,

	Element: &DocumentationScope,

	Entry_Name: &str,

	At: &str,
) -> bool {
	let Doc_Prefix =
		format!("{}/{}/doc/", Element_Prefix(LandRoot, Element), Tree::Path,);

	let Some(Suffix) = Entry_Name.strip_prefix(&format!("{}.", Element.Name))
	else {
		return false;
	};

	if Suffix == Shared_Suffix {
		return SHARED_FILES
			.iter()
			.chain(SHARED_DIRECTORIES.iter())
			.any(|Name| At == format!("{Doc_Prefix}{Name}"));
	}

	At == format!("{Doc_Prefix}{Suffix}")
		|| At == format!("{Doc_Prefix}src/{Suffix}")
		|| At == format!("{Doc_Prefix}{Suffix}.json")
}

/// Doc-tree outputs a valid crate or shared marker must include: the crate
/// directory for a crate target, or the required shared rustdoc metadata files
/// and directories for `<tree>.shared.metadata`.
pub(crate) fn Required_Outputs(
	LandRoot: &Path,

	Element: &DocumentationScope,

	Entry_Name: &str,
) -> Vec<String> {
	let Doc_Prefix =
		format!("{}/{}/doc/", Element_Prefix(LandRoot, Element), Tree::Path,);

	let Some(Suffix) = Entry_Name.strip_prefix(&format!("{}.", Element.Name))
	else {
		return Vec::new();
	};

	if Suffix == Shared_Suffix {
		return [
			"crates.js",
			"src-files.js",
			"index.html",
			"search.index",
			"static.files",
		]
		.iter()
		.map(|Name| format!("{Doc_Prefix}{Name}"))
		.collect();
	}

	vec![format!("{Doc_Prefix}{Suffix}")]
}

fn Stale_Crates(Element: &DocumentationScope, Targets: &[Target]) -> bool {
	let Doc = Element.Directory.join(Tree::Path).join("doc");

	if !Doc.is_dir() {
		return false;
	}

	for Entry in Hosted::Walk::Entries::Fn(&Doc) {
		if !Entry.is_dir() {
			continue;
		}

		let Some(Name) = Entry.file_name().and_then(|Each| Each.to_str())
		else {
			continue;
		};

		if SHARED_DIRECTORIES.contains(&Name) {
			continue;
		}

		if !Targets.iter().any(|Crate| Crate.Name == Name) {
			return true;
		}
	}

	false
}

fn Clean_Crate(
	Element: &DocumentationScope,
	Crate: &Target,
) -> ErrorResultType<()> {
	let Doc = Element.Directory.join(Tree::Path).join("doc");

	for At in [Doc.join(&Crate.Name), Doc.join("src").join(&Crate.Name)] {
		if At.is_dir() {
			std::fs::remove_dir_all(&At)?;
		}
	}

	Ok(())
}

/// Whether one Element tree's shared rustdoc metadata is complete for its
/// current crate targets.
pub fn Shared_Complete(Element: &DocumentationScope) -> bool {
	match Targets(&Element.Directory) {
		Ok(Targets) if !Targets.is_empty() => {
			Shared_Complete_For(Element, &Targets)
		},

		_ => false,
	}
}

fn Shared_Complete_For(
	Element: &DocumentationScope,
	Targets: &[Target],
) -> bool {
	let Doc = Element.Directory.join(Tree::Path).join("doc");

	let Crates = match std::fs::read_to_string(Doc.join("crates.js")) {
		Ok(Text) => Text,

		Err(_) => return false,
	};

	let Sources = match std::fs::read_to_string(Doc.join("src-files.js")) {
		Ok(Text) => Text,

		Err(_) => return false,
	};

	if !Targets.iter().all(|Crate| {
		Crates.contains(Crate.Name.as_str())
			&& Sources.contains(Crate.Name.as_str())
	}) {
		return false;
	}

	if !Doc.join("index.html").is_file() {
		return false;
	}

	let Search = Doc.join("search.index");

	if !Search.is_dir() {
		return false;
	}

	let Search_Files = match Search.join("crateNames").is_dir() {
		true => {
			Hosted::Walk::FilesAnySkipping::Fn(
				&Search.join("crateNames"),
				&["js"],
				&[],
			)
		},

		false => {
			Hosted::Walk::FilesAnySkipping::Fn(
				&Search,
				&["js"],
				&["crateNames"],
			)
		},
	};

	if Search_Files.is_empty() {
		return false;
	}

	let mut Search_Text = String::new();

	for File in Search_Files {
		match std::fs::read_to_string(&File) {
			Ok(Text) => Search_Text.push_str(&Text),

			Err(_) => return false,
		}
	}

	if !Targets.iter().all(|Crate| Search_Text.contains(Crate.Name.as_str())) {
		return false;
	}

	let Static = Doc.join("static.files");

	if !Static.is_dir()
		|| Hosted::Walk::FilesAnySkipping::Fn(&Static, &[], &[]).is_empty()
	{
		return false;
	}

	for Legacy in ["search-index.js", "search-index.json"] {
		let At = Doc.join(Legacy);

		if At.is_file() {
			match std::fs::read_to_string(&At) {
				Ok(Text)
					if Targets
						.iter()
						.all(|Crate| Text.contains(Crate.Name.as_str())) => {},

				_ => return false,
			}
		}
	}

	true
}
struct Pass {
	Outcome: crate::Documentation::Render::Outcome::Struct,

	Cache: Hosted::Stage::Cache_Status,

	Why: Hosted::Stage::Why_Rebuilt,

	Input_Digest: String,

	Output_Digest: Option<String>,

	Changed: bool,
}

fn Base_Arguments() -> Vec<String> {
	let Jobs = crate::Documentation::Render::Within::Jobs().to_string();

	vec![
		"doc".to_string(),
		"--no-deps".to_string(),
		"--jobs".to_string(),
		Jobs,
		"--target-dir".to_string(),
		Tree::Path.to_string(),
	]
}

fn Execute_Pass<F>(
	LandRoot: &Path,
	Element: &DocumentationScope,
	Active: &str,
	Execute: &F,
) -> ErrorResultType<Pass>
where
	F: Fn(
		&Path,
		&[String],
	) -> ErrorResultType<::Runtime::Command::Output::CommandOutputRow>, {
	let Targets = Targets(&Element.Directory)?;

	// TypeScript-only Elements (no Cargo.toml, no Rust crates): skip entirely.
	if Targets.is_empty() {
		return Ok(Pass {
			Outcome: crate::Documentation::Render::Outcome::Struct {
				Name: Element.Name.clone(),
				Code: 0,
				Stdout: String::new(),
				Stderr: String::new(),
				Cache: Hosted::Stage::Cache_Status::Uncached,
				Why: Hosted::Stage::Why_Rebuilt::Always_Run,
				Input_Digest: String::new(),
				Output_Digest: None,
				Changed: false,
			},
			Cache: Hosted::Stage::Cache_Status::Uncached,
			Why: Hosted::Stage::Why_Rebuilt::Always_Run,
			Input_Digest: String::new(),
			Output_Digest: None,
			Changed: false,
		});
	}

	let mut Digests: Vec<String> = vec![String::new(); Targets.len()];

	let mut Library_Digest = String::new();

	for (Index, Crate) in Targets.iter().enumerate() {
		if Crate.Kind == Kind::Lib {
			let Value = Digest(LandRoot, Element, Crate, Active, "")?;

			Library_Digest = Value.clone();

			Digests[Index] = Value;
		}
	}

	for (Index, Crate) in Targets.iter().enumerate() {
		if Crate.Kind == Kind::Bin {
			Digests[Index] =
				Digest(LandRoot, Element, Crate, Active, &Library_Digest)?;
		}
	}

	let Parts: Vec<String> = Targets
		.iter()
		.zip(Digests.iter())
		.map(|(Crate, Digest)| format!("{}:{}", Crate.Name, Digest))
		.collect();

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	let Combined = Hosted::Digest::Parts::Fn(&Refs);

	let Manager = Manager(Element);

	let Shared_Identity_Value = Shared_Identity(Element, Active);

	let Shared_Decision = Hosted::Stage::Cache::Probe_Restore(
		&Manager,
		LandRoot,
		&Shared_Identity_Value,
		|Outputs| Hosted::Stage::Cache::Outputs_Current_At(LandRoot, Outputs),
	);

	let Shared_Current = Shared_Decision.Is_Hit();

	let Shared_Output_Digest =
		Shared_Decision.Marker().map(|Marker| Marker.Output_Digest.clone());

	let Stale = Stale_Crates(Element, &Targets);

	let Complete = Shared_Complete_For(Element, &Targets);

	let Full = !Shared_Current || Stale || !Complete;

	let mut Missed: Vec<usize> = Vec::new();

	if Full {
		for Index in 0..Targets.len() {
			Missed.push(Index);
		}
	} else {
		for (Index, Crate) in Targets.iter().enumerate() {
			match Probe(
				&Manager,
				LandRoot,
				Element,
				Crate,
				Active,
				&Digests[Index],
			) {
				Decision::Hit => {
					Report::Detail(
						Word::Skipped,
						&[Element.Name.as_str(), Crate.Name.as_str(), "hit"],
					);
				},

				Decision::Miss(Why) => {
					Report::Detail(
						Word::Write,
						&[
							Element.Name.as_str(),
							Crate.Name.as_str(),
							"render",
							Why.As_Str(),
						],
					);

					Missed.push(Index);
				},
			}
		}

		if Missed.is_empty() {
			::DocumentationCore::Header::Fn(LandRoot, &Element.Directory)?;

			let Outcome = crate::Documentation::Render::Outcome::Struct {
				Name: Element.Name.clone(),

				Code: 0,

				Stdout: String::new(),

				Stderr: String::new(),

				Cache: Hosted::Stage::Cache_Status::Hit,

				Why: Hosted::Stage::Why_Rebuilt::Current,

				Input_Digest: Combined.clone(),

				Output_Digest: Shared_Output_Digest.clone(),

				Changed: false,
			};

			return Ok(Pass {
				Outcome,

				Cache: Hosted::Stage::Cache_Status::Hit,

				Why: Hosted::Stage::Why_Rebuilt::Current,

				Input_Digest: Combined,

				Output_Digest: Shared_Output_Digest,

				Changed: false,
			});
		}
	}

	if Full {
		crate::Documentation::Render::Clean::Fn(&Element.Directory)?;
	} else {
		for Index in &Missed {
			Clean_Crate(Element, &Targets[*Index])?;
		}
	}

	let mut Arguments = Base_Arguments();

	if !Full {
		for Index in &Missed {
			Arguments.extend(Targets[*Index].Flags());
		}
	}

	let Done = Execute(&Element.Directory, &Arguments)?;

	if Done.Code != 0 {
		let Outcome = crate::Documentation::Render::Outcome::Struct {
			Name: Element.Name.clone(),

			Code: Done.Code,

			Stdout: Done.Stdout,

			Stderr: Done.Stderr,

			Cache: Hosted::Stage::Cache_Status::Miss,

			Why: Hosted::Stage::Why_Rebuilt::Input_Changed,

			Input_Digest: Combined.clone(),

			Output_Digest: None,

			Changed: false,
		};

		return Ok(Pass {
			Outcome,

			Cache: Hosted::Stage::Cache_Status::Miss,

			Why: Hosted::Stage::Why_Rebuilt::Input_Changed,

			Input_Digest: Combined,

			Output_Digest: None,

			Changed: false,
		});
	}

	let mut Stdout = Done.Stdout;

	let mut Stderr = Done.Stderr;

	let mut Rendered: Vec<usize> = Missed;

	if !Full && !Shared_Complete_For(Element, &Targets) {
		crate::Documentation::Render::Clean::Fn(&Element.Directory)?;

		let Full_Done = Execute(&Element.Directory, &Base_Arguments())?;

		Stdout = Full_Done.Stdout;

		Stderr = Full_Done.Stderr;

		if Full_Done.Code != 0 {
			let Outcome = crate::Documentation::Render::Outcome::Struct {
				Name: Element.Name.clone(),

				Code: Full_Done.Code,

				Stdout,

				Stderr,

				Cache: Hosted::Stage::Cache_Status::Miss,

				Why: Hosted::Stage::Why_Rebuilt::Input_Changed,

				Input_Digest: Combined.clone(),

				Output_Digest: None,

				Changed: false,
			};

			return Ok(Pass {
				Outcome,

				Cache: Hosted::Stage::Cache_Status::Miss,

				Why: Hosted::Stage::Why_Rebuilt::Input_Changed,

				Input_Digest: Combined,

				Output_Digest: None,

				Changed: false,
			});
		}

		Rendered = (0..Targets.len()).collect();
	}

	if !Shared_Complete_For(Element, &Targets) {
		return Err(RuntimeErrorEnum::Refused(format!(
			"documentation: shared metadata incomplete for {}",
			Element.Name
		)));
	}

	::DocumentationCore::Header::Fn(LandRoot, &Element.Directory)?;

	for Index in &Rendered {
		let Crate = &Targets[*Index];

		let _ = Record(
			&Manager,
			LandRoot,
			Element,
			Crate,
			Active,
			&Digests[*Index],
		);

		let _ = crate::Documentation::Render::Item::Sync(
			Element,
			Crate,
			&Digests[*Index],
		);
	}

	let Shared_Outputs_Value = Shared_Outputs(LandRoot, Element);

	let mut Output_Digest: Option<String> = None;

	if !Shared_Outputs_Value.is_empty() {
		let Digest_Value =
			Hosted::Stage::Cache::Digest_Outputs(&Shared_Outputs_Value);

		let Marker = Hosted::Stage::Cache::Marker::New(
			&format!(
				"Maintain.Documentation.Crate.{}.{}",
				Element.Name, Shared_Suffix
			),
			&Shared_Identity_Value,
			&Digest_Value,
			Shared_Outputs_Value,
		);

		let _ = Hosted::Stage::Cache::Record(
			&Manager,
			LandRoot,
			&Shared_Identity_Value,
			&Marker,
		);

		Output_Digest = Some(Digest_Value);
	}

	let Outcome = crate::Documentation::Render::Outcome::Struct {
		Name: Element.Name.clone(),

		Code: 0,

		Stdout,

		Stderr,

		Cache: Hosted::Stage::Cache_Status::Miss,

		Why: Hosted::Stage::Why_Rebuilt::Input_Changed,

		Input_Digest: Combined.clone(),

		Output_Digest: Output_Digest.clone(),

		Changed: true,
	};

	Ok(Pass {
		Outcome,

		Cache: Hosted::Stage::Cache_Status::Miss,

		Why: Hosted::Stage::Why_Rebuilt::Input_Changed,

		Input_Digest: Combined,

		Output_Digest,

		Changed: true,
	})
}

/// Run one incremental per-crate render pass with an injected command
/// executor.
pub fn Run<F>(
	LandRoot: &Path,
	Element: &DocumentationScope,
	Active: &str,
	Execute: F,
) -> ErrorResultType<crate::Documentation::Render::Outcome::Struct>
where
	F: Fn(
		&Path,
		&[String],
	) -> ErrorResultType<::Runtime::Command::Output::CommandOutputRow>, {
	let Stage = format!("Maintain.Documentation.Crate.{}", Element.Name);

	let Owner =
		"Element/Maintain/Configuration/Source/Documentation/Render/Crate.rs";

	let ((Result, Detail), Measured) = Hosted::Stage::Measure(
		|| -> (
			ErrorResultType<crate::Documentation::Render::Outcome::Struct>,
			Hosted::Stage::Detail,
		) {
			match Execute_Pass(LandRoot, Element, Active, &Execute) {
				Ok(Passed) => {
					let mut Detail =
						Hosted::Stage::Detail::New(Passed.Cache, Passed.Why)
							.With_Changed(Passed.Changed)
							.With_Success(Passed.Outcome.Code == 0)
							.With_Input(Passed.Input_Digest.as_str());

					if let Some(Digest) = &Passed.Output_Digest {
						Detail = Detail.With_Output(Digest.as_str());
					}

					(Ok(Passed.Outcome), Detail)
				},

				Err(Cause) => {
					let Detail = Hosted::Stage::Detail::New(
						Hosted::Stage::Cache_Status::Uncached,
						Hosted::Stage::Why_Rebuilt::Unknown,
					)
					.With_Success(false);

					(Err(Cause), Detail)
				},
			}
		},
	);

	let _ = ::Generator::Stage::Record(&Stage, Owner, Measured, Detail);

	if let Ok(Outcome) = &Result {
		if Outcome.Code == 0 {
			if let Ok(Manifest) =
				crate::Documentation::Publish::Manifest::Fn(LandRoot, Element)
			{
				let _ = crate::Documentation::Publish::Cache::Record(
					LandRoot, &Manifest,
				);
			}
		}
	}

	Result
}

/// Render one Element tree incrementally through the per-crate cache.
pub fn Fn(
	LandRoot: &Path,
	Element: &DocumentationScope,
) -> ErrorResultType<crate::Documentation::Render::Outcome::Struct> {
	let Active = ::DocumentationCore::Active::Fn()?;

	Run(LandRoot, Element, &Active, |Directory, Arguments| {
		let Borrowed: Vec<&str> =
			Arguments.iter().map(String::as_str).collect();

		::Runtime::Command::Run::Fn("cargo", &Borrowed, Directory)
	})
}

use std::path::{Path, PathBuf};

use Evidential::Record::Word::Enum::RecordWord as Word;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Report;
use ::DocumentationCore::{Scope::DocumentationScope, Tree};
