//! # Tools::Derive: `Hosted::Derivation::Domain` adapters over the tool derivations
//!
//! ## Contract
//!
//! - `TauriSurfaceDomain`: input `{ Root }`; output `TauriSurfaceOutput {
//!   Manifest, Files }`. Calls
//!   `Tools::TauriSurface::Surface::Render::All::Fn` and
//!   `Tools::TauriSurface::Manifest::From::Fn`; `Artifacts` maps the
//!   rendered texts to absolute paths under `Root` so `Machine::Emit` writes
//!   them through the shared write-if-changed path.
//!   `Tools::TauriSurface::Surface::Render::All::Fn` emits both the historical
//!   aggregate `default` artifacts and the additive per-profile projection
//!   (`SecurityProfiles.rs`, `permissions/profiles/<profile>.toml`) derived
//!   from the canonical profile/feature inputs; the profile-exact capability
//!   document stays in memory on
//!   `Profile::Row::ProfileProjection::Struct.CapabilityJSON` for the
//!   opt-in build override, and no per-profile JSON or `Manifest.json` file is
//!   emitted. `Fingerprint` delegates to `TauriSurface_Fingerprint` (relative
//!   paths + bytes only, no absolute root, including the profile inputs);
//!   `Provenance` copies the canonical `Land.Certificate/1` fields rendered
//!   into `Generated/Tauri/Certificate.json`.
//! - `BuildConfigurationDomain`: input `{ Root }`; output
//!   `BuildConfigurationOutput { Checks }` mapped from
//!   `ToolsCore::BuildConfig::Check`; `Derive` records every non-pass row as a
//!   finding (`error` -> `Error`, `warning` -> `Warning`, `info` -> `Note`) and
//!   `Provenance` stamps generator, regeneration command, `DirectiveOnly`
//!   policy, the `Checks` invariant (`Ok` when no error row remains) and row
//!   counts in `Metadata`.
//! - `NLSDomain`: input `{ Root, Locale, Directories }`; output `NLSOutput {
//!   Checks, Files, Digest }`: `Checks` mapped from
//!   `ToolsCore::NLS::ValidateDirectories`, plus the typed extension-manifest
//!   NLS and locale-registry projections rendered by
//!   `ToolsCore::NLS::Projection` (`Files`, `Digest`). `Artifacts` maps those
//!   rendered texts to absolute paths under `Root`, so `Machine::Emit` writes
//!   them write-if-changed and `Maintain Build` regenerates them before
//!   consumers compile; findings and provenance follow the same shape as
//!   `BuildConfigurationDomain`.
//! - `Fingerprint` records the root, every direct source path (descriptor,
//!   handler registrations, webview roots, config profiles, MIME table) and
//!   every option, so the shared Deriver cache keys on all inputs.
//! - `Derive` stays pure: only reads sources; `Artifacts` supplies the writes.
//!
//! ## Limits
//!
//! - The generic Deriver engine (`Hosted::Derivation`) owns keys, caching,
//!   certificates, findings and emission; these adapters only map typed inputs
//!   and outputs to the existing single implementation.
//! - Does not wire Mountain's build or the validator registry; callers use
//!   `Machine::Derive::<Domain>` / `Machine::Emit::<Domain>` directly.
//! - The convenience helpers (`DeriveTauriSurface`, `EmitTauriSurface`,
//!   `DeriveBuildConfig`, `DeriveNLS`, `TauriSurface_Key`) run on
//!   `Derivation::Catalog::Shared_Machine()`, so memoization and stats survive
//!   across calls and the facts prelude keeps Rest facts fresh before keying.
//!
//! Because: Elements should call one derivation machine over typed domains
//! instead of reading generated projections or re-implementing the parsers.

// Canonical ConfigurationTauriSurfaceInput Container kind (`Body =
// TauriSurfaceInput`).
Common::Define_Notice_Kind!(
	TauriSurfaceInputKind,
	"ConfigurationTauriSurfaceInput",
	TauriSurfaceInput,
	Columns = ["Root"]
);

/// Canonical Container row for one TauriSurfaceInput.
pub type TauriSurfaceInputContainer =
	Common::Notice::Row<TauriSurfaceInputKind>;

impl TauriSurfaceInput {
	/// Wraps this TauriSurfaceInput row as one canonical Container row.
	pub fn As_Container(&self) -> TauriSurfaceInputContainer {
		TauriSurfaceInputContainer::From_Body(
			String::from("ConfigurationTauriSurfaceInput"),
			self.clone(),
		)
	}
}

/// Validates one RenderedFile row: Path is required.
pub fn Validate_RenderedFile(Body: &RenderedFile) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from(
			"ConfigurationRenderedFile: Path is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationRenderedFile Container kind (`Body = RenderedFile`).
Common::Define_Notice_Kind!(
	RenderedFileKind,
	"ConfigurationRenderedFile",
	RenderedFile,
	Columns = ["Path", "Text"],
	Validate = Validate_RenderedFile
);

/// Canonical Container row for one RenderedFile.
pub type RenderedFileContainer = Common::Notice::Row<RenderedFileKind>;

impl RenderedFile {
	/// Wraps this RenderedFile row as one canonical Container row.
	pub fn As_Container(&self) -> RenderedFileContainer {
		RenderedFileContainer::From_Body(
			format!("ConfigurationRenderedFile:{}", self.Path),
			self.clone(),
		)
	}
}

// Canonical ConfigurationTauriSurfaceOutput Container kind (`Body =
// TauriSurfaceOutput`).
Common::Define_Notice_Kind!(
	TauriSurfaceOutputKind,
	"ConfigurationTauriSurfaceOutput",
	TauriSurfaceOutput,
	Columns = ["Manifest", "Files"]
);

/// Canonical Container row for one TauriSurfaceOutput.
pub type TauriSurfaceOutputContainer =
	Common::Notice::Row<TauriSurfaceOutputKind>;

impl TauriSurfaceOutput {
	/// Wraps this TauriSurfaceOutput row as one canonical Container row.
	pub fn As_Container(&self) -> TauriSurfaceOutputContainer {
		TauriSurfaceOutputContainer::From_Body(
			String::from("ConfigurationTauriSurfaceOutput"),
			self.clone(),
		)
	}
}

// Canonical ConfigurationBuildConfigurationInput Container kind (`Body =
// BuildConfigurationInput`).
Common::Define_Notice_Kind!(
	BuildConfigurationInputKind,
	"ConfigurationBuildConfigurationInput",
	BuildConfigurationInput,
	Columns = ["Root"]
);

/// Canonical Container row for one BuildConfigurationInput.
pub type BuildConfigurationInputContainer =
	Common::Notice::Row<BuildConfigurationInputKind>;

impl BuildConfigurationInput {
	/// Wraps this BuildConfigurationInput row as one canonical Container row.
	pub fn As_Container(&self) -> BuildConfigurationInputContainer {
		BuildConfigurationInputContainer::From_Body(
			String::from("ConfigurationBuildConfigurationInput"),
			self.clone(),
		)
	}
}

// Canonical ConfigurationBuildConfigurationOutput Container kind (`Body =
// BuildConfigurationOutput`).
Common::Define_Notice_Kind!(
	BuildConfigurationOutputKind,
	"ConfigurationBuildConfigurationOutput",
	BuildConfigurationOutput,
	Columns = ["Checks"]
);

/// Canonical Container row for one BuildConfigurationOutput.
pub type BuildConfigurationOutputContainer =
	Common::Notice::Row<BuildConfigurationOutputKind>;

impl BuildConfigurationOutput {
	/// Wraps this BuildConfigurationOutput row as one canonical Container row.
	pub fn As_Container(&self) -> BuildConfigurationOutputContainer {
		BuildConfigurationOutputContainer::From_Body(
			String::from("ConfigurationBuildConfigurationOutput"),
			self.clone(),
		)
	}
}

// Canonical ConfigurationNLSInput Container kind (`Body = NLSInput`).
Common::Define_Notice_Kind!(
	NLSInputKind,
	"ConfigurationNLSInput",
	NLSInput,
	Columns = ["Root", "Locale", "Directories"]
);

/// Canonical Container row for one NLSInput.
pub type NLSInputContainer = Common::Notice::Row<NLSInputKind>;

impl NLSInput {
	/// Wraps this NLSInput row as one canonical Container row.
	pub fn As_Container(&self) -> NLSInputContainer {
		NLSInputContainer::From_Body(
			String::from("ConfigurationNLSInput"),
			self.clone(),
		)
	}
}

/// Validates one NLSOutput row: Digest is required.
pub fn Validate_NLSOutput(Body: &NLSOutput) -> Result<(), String> {
	if Body.Digest.trim().is_empty() {
		return Err(String::from("ConfigurationNLSOutput: Digest is required"));
	}

	Ok(())
}

// Canonical ConfigurationNLSOutput Container kind (`Body = NLSOutput`).
Common::Define_Notice_Kind!(
	NLSOutputKind,
	"ConfigurationNLSOutput",
	NLSOutput,
	Columns = ["Checks", "Files", "Digest"],
	Validate = Validate_NLSOutput
);

/// Canonical Container row for one NLSOutput.
pub type NLSOutputContainer = Common::Notice::Row<NLSOutputKind>;

impl NLSOutput {
	/// Wraps this NLSOutput row as one canonical Container row.
	pub fn As_Container(&self) -> NLSOutputContainer {
		NLSOutputContainer::From_Body(
			format!("ConfigurationNLSOutput:{}", self.Digest),
			self.clone(),
		)
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{Artifact, Context, Domain, Error, Fingerprint};
use ::Generator::Validate::CheckRow;

/// Domain id of the Tauri surface derivation.
pub const TAURI_SURFACE_DOMAIN_ID: &str = "tools.tauri-surface";

/// Domain id of the build configuration derivation.
pub const BUILD_CONFIG_DOMAIN_ID: &str = "tools.build-config";

/// Domain id of the NLS artefact validation derivation.
pub const NLS_DOMAIN_ID: &str = "tools.nls";

/// Map one shared `ValidateModel::Report` into serialisable rows.
pub fn Check_Rows(Report: &::ValidateModel::Report::Report) -> Vec<CheckRow> {
	Report
		.Results
		.iter()
		.map(|Each| {
			CheckRow {
				Check: Each.Check.clone(),

				Detail: Each.Detail.clone(),

				Level: Each.Level.As_Str().to_string(),
			}
		})
		.collect()
}

/// Input of the Tauri surface domain.
#[derive(Debug, Clone)]
pub struct TauriSurfaceInput {
	/// The Land root.
	pub Root: PathBuf,
}

/// One rendered artefact in the Tauri surface output.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RenderedFile {
	/// Repo-relative artefact path.
	pub Path: String,

	/// Rendered text.
	pub Text: String,
}

/// Output of the Tauri surface domain: the typed surface manifest plus the
/// rendered artefact texts `Machine::Emit` writes.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TauriSurfaceOutput {
	/// Typed facts and SHA-256 digests of every artefact.
	pub Manifest: crate::Tools::TauriSurface::Manifest::Row::SurfaceManifest::Struct,

	/// Rendered artefact texts, in generation order.
	pub Files: Vec<RenderedFile>,
}

/// The Tauri surface derivation domain.
pub struct TauriSurfaceDomain;

impl Domain for TauriSurfaceDomain {
	type Input = TauriSurfaceInput;

	type Output = TauriSurfaceOutput;

	const ID: &'static str = TAURI_SURFACE_DOMAIN_ID;

	const VERSION: &'static str = "2";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		TauriSurface_Fingerprint(&Input.Root)
	}

	fn Derive(
		Input: &Self::Input,

		_Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		use crate::Tools::TauriSurface;

		let Rendered = TauriSurface::Surface::Render::All::Fn(&Input.Root)
			.map_err(|Cause| Error::Fn(Self::ID, Cause))?;

		Ok(TauriSurfaceOutput {
			Manifest: TauriSurface::Manifest::From::Fn(&Input.Root, &Rendered)
				.map_err(|Cause| Error::Fn(Self::ID, Cause))?,
			Files: Rendered
				.Files
				.iter()
				.map(|(Path, Text)| {
					RenderedFile { Path: Path.clone(), Text: Text.clone() }
				})
				.collect::<Vec<_>>(),
		})
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input: &Self::Input, Output: &Self::Output) -> Vec<Artifact> {
		Output
			.Files
			.iter()
			.map(|File| {
				Artifact {
					Path: Input.Root.join(&File.Path),

					Text: File.Text.clone(),
				}
			})
			.collect()
	}

	fn Provenance(
		_Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		if let Some(Rendered) = Output
			.Files
			.iter()
			.find(|Each| {
				Each.Path
					== crate::Tools::TauriSurface::Constant::Artifact::Certificate::Const
			})
		{
			if let Ok(Parsed) = Hosted::Certificate::Parse(&Rendered.Text) {
				Hosted::Certificate::Attach(Certificate, &Parsed);
			}
		}
	}
}

/// Canonical checkout-independent fingerprint of the Tauri surface inputs:
/// the domain id/version, then every source file from
/// `Tools::TauriSurface::Manifest::Input::Files::Fn` as its relative path followed by
/// its raw bytes, then the typed `Upstream.TauriConfig` fact section digest
/// instead of the whole `Target/Knowledge.redb` file. No absolute root or
/// missing-path spelling enters the key.
///
/// # Errors
///
/// Returns an input error when a source file cannot be read.
pub fn TauriSurface_Fingerprint(Root: &Path) -> Result<Fingerprint, Error> {
	use Hosted::Derivation::Incremental::Part;

	let Files = crate::Tools::TauriSurface::Manifest::Input::Files::Fn(Root)
		.map_err(|Cause| Error::Fn(TAURI_SURFACE_DOMAIN_ID, Cause))?;

	let Version = <TauriSurfaceDomain as Domain>::VERSION;

	let mut Parts: Vec<Part> = Vec::with_capacity(Files.len() + 2);

	Parts.push(Part::Text(TAURI_SURFACE_DOMAIN_ID));

	Parts.push(Part::Text(Version));

	for Relative in &Files {
		Parts.push(Part::Labeled(Relative.clone(), Root.join(Relative)));
	}

	let (Section_SHA, Section_Bytes) =
		crate::Tools::TauriSurface::Manifest::Input::Section::Fn(Root)
			.map_err(|Cause| Error::Fn(TAURI_SURFACE_DOMAIN_ID, Cause))?;

	Parts.push(Part::Text(
		crate::Tools::TauriSurface::Constant::Fact::TauriConfigFactSection::Const,
	));

	Parts.push(Part::Text(&Section_SHA));

	Parts.push(Part::Text(&Section_Bytes.to_string()));

	// Ordered raw-byte parts are byte-identical to the previous
	// `Text(id)`, `Text(version)`, `Text(relative)`, `Path(file)` loop. The
	// shared helper adds opt-in metadata-validated base-key reuse and
	// bounded parallel reads; the key and certificate rows are unchanged.
	Hosted::Derivation::Incremental::Fingerprint_Of(
		TAURI_SURFACE_DOMAIN_ID,
		Version,
		&Root.to_string_lossy(),
		&Parts,
	)
}

/// Content-addressed base key of the Tauri surface derivation for `Root`,
/// computed through the shared engine over `TauriSurface_Fingerprint`.
///
/// # Errors
///
/// Returns the engine's input error when a source file cannot be read.
pub fn TauriSurface_Key(Root: &Path) -> Result<Hosted::Derivation::Key, Error> {
	crate::Derivation::Catalog::Shared_Machine().Key_Of::<TauriSurfaceDomain>(
		&TauriSurfaceInput { Root: Root.to_path_buf() },
	)
}

/// Input of the build configuration domain.
#[derive(Debug, Clone)]
pub struct BuildConfigurationInput {
	/// The Land root.
	pub Root: PathBuf,
}

/// Output of the build configuration domain.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BuildConfigurationOutput {
	/// Validator rows in report order.
	pub Checks: Vec<CheckRow>,
}

/// The build configuration derivation domain.
pub struct BuildConfigurationDomain;

impl Domain for BuildConfigurationDomain {
	type Input = BuildConfigurationInput;

	type Output = BuildConfigurationOutput;

	const ID: &'static str = BUILD_CONFIG_DOMAIN_ID;

	const VERSION: &'static str = "1";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Fp.Text(&Input.Root.to_string_lossy());

		for Relative in [
			".cargo/config.toml",
			"Cargo.toml",
			"Element/Mountain/tauri.conf.json",
			"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/TauriConfigOverride.rs",
			"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Execute.rs",
			"Element/Mountain/Composition/Configuration/Source/Tauri/Configure_Tauri.rs",
		] {
			AddIfExists(&mut Fp, &Input.Root.join(Relative))?;
		}

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Report = ::ToolsCore::BuildConfig::Check(&Input.Root);

		let Output = BuildConfigurationOutput { Checks: Check_Rows(&Report) };

		Record_Checks(Context, &Output.Checks);

		Ok(Output)
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Provenance(
		_Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		Stamp_Checks(
			&Output.Checks,
			"Maintain Tools BuildConfig",
			"cargo run -q -p Maintain -- Tools BuildConfig",
			Certificate,
		);
	}
}

/// Input of the NLS validation domain.
#[derive(Debug, Clone)]
pub struct NLSInput {
	/// The Land root.
	pub Root: PathBuf,

	/// Optional translated message array to compare.
	pub Locale: Option<PathBuf>,

	/// Explicit output directories; empty means discover under Rest's bundle
	/// root.
	pub Directories: Vec<PathBuf>,
}

/// Output of the NLS validation domain.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct NLSOutput {
	/// Validator rows in report order.
	pub Checks: Vec<CheckRow>,

	/// Rendered typed NLS projections emitted by the domain.
	pub Files: Vec<RenderedFile>,

	/// SHA-256 of the canonical typed projection rows.
	pub Digest: String,
}

/// The NLS validation derivation domain.
pub struct NLSDomain;

impl Domain for NLSDomain {
	type Input = NLSInput;

	type Output = NLSOutput;

	const ID: &'static str = NLS_DOMAIN_ID;

	const VERSION: &'static str = "2";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Fp.Text(&Input.Root.to_string_lossy());

		AddIfExists(&mut Fp, &Input.Root.join(::ToolsCore::NLS::BUNDLE_ROOT))?;

		if let Some(Locale) = &Input.Locale {
			Fp.Text(&Locale.to_string_lossy());

			AddIfExists(&mut Fp, Locale)?;
		}

		for Directory in &Input.Directories {
			Fp.Text(&Directory.to_string_lossy());

			AddIfExists(&mut Fp, Directory)?;
		}

		match ::ToolsCore::NLS::Projection::Input_Files(&Input.Root) {
			Ok(Files) => {
				for Relative in Files {
					AddIfExists(&mut Fp, &Input.Root.join(Relative))?;
				}
			},

			Err(Cause) => {
				Fp.Text("nls-upstream-inputs-missing");

				Fp.Text(&Cause);
			},
		}

		for Relative in [
			"Element/Maintain/ToolsCore/Source/NLS.rs",
			"Element/Maintain/ToolsCore/Source/NLS/Projection.rs",
			"Element/Common/Configuration/Source/Workbench/Localization/LocaleLabels.rs",
		] {
			AddIfExists(&mut Fp, &Input.Root.join(Relative))?;
		}

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Report = ::ToolsCore::NLS::ValidateDirectories(
			&Input.Root,
			Input.Locale.as_deref(),
			&Input.Directories,
		);

		let mut Checks = Check_Rows(&Report);

		let mut Files = Vec::new();

		let mut Digest = String::new();

		match ::ToolsCore::NLS::Projection::Derive(&Input.Root) {
			Ok(Derived) => {
				Digest = Derived.Digest.clone();

				Files = Derived
					.Files
					.iter()
					.map(|File| {
						RenderedFile {
							Path: File.Path.clone(),

							Text: File.Text.clone(),
						}
					})
					.collect();
			},

			Err(Cause) => {
				Checks.push(CheckRow {
					Check: String::from("NLS typed projection derivation"),

					Detail: Cause,

					Level: String::from("error"),
				});
			},
		}

		let Output = NLSOutput { Checks, Files, Digest };

		Record_Checks(Context, &Output.Checks);

		Ok(Output)
	}

	fn Artifacts(Input: &Self::Input, Output: &Self::Output) -> Vec<Artifact> {
		Output
			.Files
			.iter()
			.map(|File| {
				Artifact {
					Path: Input.Root.join(&File.Path),

					Text: File.Text.clone(),
				}
			})
			.collect()
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Provenance(
		_Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		Stamp_Checks(
			&Output.Checks,
			"Maintain Tools NLS",
			"cargo run -q -p Maintain -- Tools NLS",
			Certificate,
		);

		// The NLS domain emits four typed projection files (Rust + TypeScript)
		// owned by the generation ledger row `tools.nls`, so its certificate
		// policy is CheckedIn, not the DirectiveOnly policy of a validator-only
		// row.
		Certificate.Policy = String::from("CheckedIn");

		Certificate.Metadata.insert(
			String::from("ProjectionDigest"),
			serde_json::json!(Output.Digest),
		);

		Certificate.Metadata.insert(
			String::from("ProjectionFiles"),
			serde_json::json!(Output.Files.len()),
		);
	}
}

/// Record every non-pass validator row as a derivation finding.
fn Record_Checks(Context: &Context<'_>, Checks: &[CheckRow]) {
	for Each in Checks {
		Context.Finding(
			match Each.Level.as_str() {
				"error" => Hosted::Derivation::Severity::Error,

				"warning" => Hosted::Derivation::Severity::Warning,

				"info" => Hosted::Derivation::Severity::Note,

				_ => continue,
			},
			&Each.Check,
			&Each.Detail,
			None,
		);
	}
}

/// Stamp canonical `Land.Certificate/1` provenance for one validator-row
/// domain: generator, regeneration command, `DirectiveOnly` policy (no emitted
/// artifact), the `Checks` invariant and row counts/rows in `Metadata`.
fn Stamp_Checks(
	Checks: &[CheckRow],

	Generator: &str,

	Regen: &str,

	Certificate: &mut Hosted::Derivation::Certificate,
) {
	let Count =
		|Level: &str| Checks.iter().filter(|Each| Each.Level == Level).count();

	let Errors = Count("error");

	let Warnings = Count("warning");

	Certificate.Generator = Generator.to_string();

	Certificate.Regen = Regen.to_string();

	Certificate.Policy = String::from("DirectiveOnly");

	Certificate.Invariants = vec![Hosted::Certificate::Invariant {
		ID: String::from("Checks"),

		Ok: Errors == 0,

		Detail: format!(
			"rows={} errors={Errors} warnings={Warnings} pass={} info={}",
			Checks.len(),
			Count("pass"),
			Count("info")
		),
	}];

	let mut Metadata = BBTreeMap::new();

	Metadata.insert(String::from("Checks"), serde_json::json!(Checks.len()));

	Metadata.insert(String::from("Errors"), serde_json::json!(Errors));

	Metadata.insert(String::from("Warnings"), serde_json::json!(Warnings));

	Metadata.insert(
		String::from("Rows"),
		serde_json::to_value(Checks).unwrap_or(serde_json::Value::Null),
	);

	Certificate.Metadata = Metadata;
}

/// Add one direct source path to a fingerprint; missing optional inputs are
/// recorded by name instead of failing the derivation. Directories are walked
/// in deterministic order because `Fingerprint::Path` reads one file.
fn AddIfExists(Fp: &mut Fingerprint, Path: &Path) -> Result<(), Error> {
	if !Path.exists() {
		Fp.Text(&format!("missing:{}", Path.display()));

		return Ok(());
	}

	if Path.is_dir() {
		return AddDirectory(Fp, Path, Path);
	}

	Fp.Path(Path)?;

	Ok(())
}

/// Recursively add every file below `Directory`, recording its relative path
/// before its digest, through the shared `Hosted::Scan::Files` walker.
fn AddDirectory(
	Fp: &mut Fingerprint,

	Root: &Path,

	Directory: &Path,
) -> Result<(), Error> {
	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &[],

		Suffixes: &[],

		Skip_Directories: &[],

		Skip_Directory_Prefix: &[],

		Skip_File: None,

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: true,

		Refuse_Errors: true,
	};

	let Files = Hosted::Scan::Files::Try(Directory, &Options)
		.map_err(|Why| Error::Fn("tools.fingerprint", Why))?;

	for Full in Files {
		let Relative = Hosted::Path::Relative_Or::Fn(Root, &Full);

		Fp.Text(&format!("path:{Relative}"));

		Fp.Path(&Full)?;
	}

	Ok(())
}

/// Derive the Tauri surface through the shared machine.
///
/// # Errors
///
/// Returns the shared Deriver error (fingerprint, cache or domain failure).
pub fn DeriveTauriSurface(
	Root: &Path,
) -> Result<Hosted::Derivation::Outcome<TauriSurfaceOutput>, Error> {
	crate::Derivation::Catalog::Shared_Machine().Derive::<TauriSurfaceDomain>(
		&TauriSurfaceInput { Root: Root.to_path_buf() },
	)
}

/// Derive and emit the Tauri surface artefacts through the shared machine.
///
/// # Errors
///
/// Returns the shared Deriver error (fingerprint, cache, domain or write
/// failure).
pub fn EmitTauriSurface(
	Root: &Path,
) -> Result<Hosted::Derivation::Emission<TauriSurfaceOutput>, Error> {
	crate::Derivation::Catalog::Shared_Machine().Emit::<TauriSurfaceDomain>(
		&TauriSurfaceInput { Root: Root.to_path_buf() },
	)
}

/// Derive the build configuration facts through the shared machine.
///
/// # Errors
///
/// Returns the shared Deriver error (fingerprint, cache or domain failure).
pub fn DeriveBuildConfig(
	Root: &Path,
) -> Result<Hosted::Derivation::Outcome<BuildConfigurationOutput>, Error> {
	crate::Derivation::Catalog::Shared_Machine()
		.Derive::<BuildConfigurationDomain>(&BuildConfigurationInput {
			Root: Root.to_path_buf(),
		})
}

/// Derive the NLS validation rows through the shared machine.
///
/// # Errors
///
/// Returns the shared Deriver error (fingerprint, cache or domain failure).
pub fn DeriveNLS(
	Root: &Path,

	Locale: Option<PathBuf>,

	Directories: Vec<PathBuf>,
) -> Result<Hosted::Derivation::Outcome<NLSOutput>, Error> {
	crate::Derivation::Catalog::Shared_Machine().Derive::<NLSDomain>(
		&NLSInput { Root: Root.to_path_buf(), Locale, Directories },
	)
}
