//! # Gate::Check::Surface::Template_Check: `Maintain Gate` covers the generated template projections
//!
//! ## Contract
//!
//! - `Fn`: run the one template projection (`Template::Run::Fn`) in its dry-run
//!   form and refuse when any projected artefact (Element index, `.npmrc`,
//!   `.config/land/generated/profiles/*.toml`, `pairings.toml`, `aliases.toml`,
//!   Cargo config, tsconfig check, the layered `.env.Land*` files and their
//!   `.Sample` fallbacks, the land-config environment inventory, prefixes and
//!   profile aliases, and the `.prettierignore`, `rustfmt.toml` and
//!   `.vscode/settings.json` exclusion mirrors) differs from what its authored
//!   source would render.
//! - `Input_Digest(LandRoot)`: complete semantic digest of every Template::Run
//!   read - template sources (`Element/*/Source/Template.rs`,
//!   `Element/*/Template.rs`), Element index (`Element/README.md`,
//!   `Element/*/README.md`), `.npmrc` targets, `.cargo/config.toml`,
//!   `Element/*/tsconfig.check.json`, `.config/land/generated` outputs,
//!   `.config/land/profiles.toml`, `.vscode/land-config.json`, `Cargo.toml`,
//!   `Element/*/Cargo.toml`, Mountain icon art and `tauri.conf.prod.json` -
//!   through `Gate::Complete_Inputs::Digest` (Hosted::Scan stamp caches).
//! - The dry-run pass outcome is cached through `Outcome_Cache` (shared
//!   `maintain-gate` verification ledger, slot `TemplateCheck/outcome`): a
//!   verified hit skips `Template::Run`; a miss runs it, records only a pass
//!   and evicts any stale pass marker on failure. `LAND_GATE_OUTCOME_RECHECK=1`
//!   forces a recheck and `LAND_REACTOR_BUILD=0` disables the cache.
//! - `MUST` reuse the same projection the `Maintain Template` writer and
//!   `Maintain Template --Check` read (mechanism: one `Template::Run::Fn::Fn`
//!   call); no second list of projected files lives here.
//! - `MUST NOT` write: the dry-run flag is always `true`.
//! - Refuses with the regeneration command in the detail so a stale generated
//!   profile matrix is fixed by `Maintain Template`, never by hand-editing the
//!   generated files.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.
//! - Does not name which artefact differs: `Maintain Template --Check` and the
//!   per-file `Show` lines report that; this gate keeps `Maintain Gate` honest
//!   about the generated route-profile matrix.

const Check: &str = "TemplateCheck";

const Owner: &str = "Element/Maintain/Configuration/Source/Gate/Check/Surface/Template_Check.rs";

const Schema: &str = "land.template-check/1";

const Inputs: &[&str] = &[
	"Element/Maintain/Configuration/Source/Gate/Check/Surface/Template_Check.rs",
	"Element/Maintain/Configuration/Source/Template",
	"Element/Maintain/Configuration/Source/Template.rs",
	".env.Land*",
	"Element/Maintain/Format/Source/Exclusion",
	"Element/Maintain/Format/Source/Exclusion.rs",
	".prettierignore",
	"rustfmt.toml",
	".vscode/settings.json",
	".gitignore",
	"turbo.json",
	"Element/Maintain/Configuration/Source/Registry.rs",
	"Element/Maintain/Configuration/Source/Registry",
	"Element/Maintain/GeneratorRegistry/Source",
	"Element/Maintain/Configuration/Source/Configuration",
	"Element/Maintain/Configuration/Source/Configuration.rs",
	"Element/Maintain/ConfigurationCore/Source",
	"Element/Maintain/ConfigurationCore/Cargo.toml",
	".config/land/profiles.toml",
	".vscode/land-config.json",
	"Cargo.toml",
	"Element/*/Cargo.toml",
	Common::Profile::Layout::Build::GeneratedDirectory::Const,
	".npmrc",
	"Element/*/.npmrc",
	".cargo/config.toml",
	"Element/*/tsconfig.check.json",
	"Element/README.md",
	"Element/*/README.md",
	"Element/*/Source/Template.rs",
	"Element/*/Template.rs",
	"Element/Mountain/*.svg",
	"Element/Mountain/tauri.conf.prod.json",
];

fn Generator() -> String { format!("Maintain.Gate.TemplateCheck@{Schema}") }

fn Configuration() -> [(&'static str, &'static str); 2] {
	[("check", Check), ("schema", Schema)]
}

/// Complete declared inputs of the template projection dry-run.
pub fn Declared_Inputs() -> &'static [&'static str] { Inputs }

/// Complete semantic input digest of the template projection dry-run.
pub fn Input_Digest(LandRoot: &Path) -> String {
	crate::Gate::Complete_Inputs::Digest(LandRoot, Inputs)
}

/// Probe the cached template-check pass outcome for tests and reports.
pub fn Cache_Probe(
	LandRoot: &Path,
) -> Result<Hosted::Stage::Cache::Probe, String> {
	let Digest = Input_Digest(LandRoot);

	let Config = Configuration();

	crate::Gate::Generation::At::Outcome_Cache::Probe(
		LandRoot,
		Check,
		"outcome",
		&Digest,
		Owner,
		&Generator(),
		&Config,
	)
}

/// Record a passing template-check outcome for tests and reports.
pub fn Cache_Record(LandRoot: &Path) -> bool {
	let Digest = Input_Digest(LandRoot);

	let Config = Configuration();

	crate::Gate::Generation::At::Outcome_Cache::Record(
		LandRoot,
		Check,
		"outcome",
		&Digest,
		Owner,
		&Generator(),
		&Config,
	)
}

/// Evict a recorded template-check outcome.
pub fn Cache_Invalidate(LandRoot: &Path) -> bool {
	let Digest = Input_Digest(LandRoot);

	let Config = Configuration();

	crate::Gate::Generation::At::Outcome_Cache::Invalidate(
		LandRoot,
		Check,
		"outcome",
		&Digest,
		Owner,
		&Generator(),
		&Config,
	)
}

/// Whether every generated template projection equals what its authored source
/// would render.
///
/// # Errors
///
/// Returns a message naming the regeneration command when any projection is
/// stale, or the renderer's error when a projection cannot be read.
pub fn Fn() -> Result<(), String> {
	let LandRoot =
		::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Digest = Input_Digest(&LandRoot);

	let Config = Configuration();

	if let Ok(Probe) = crate::Gate::Generation::At::Outcome_Cache::Probe(
		&LandRoot,
		Check,
		"outcome",
		&Digest,
		Owner,
		&Generator(),
		&Config,
	) {
		if Probe.Is_Hit() {
			return Ok(());
		}
	}

	let Result = match crate::Template::Run::Fn::Fn(&LandRoot, true, None) {
		Ok(false) => Ok(()),

		Ok(true) => {
			Err(String::from(
				"generated template projections differ from their authored \
				 sources (Element index, .npmrc, \
				 .config/land/generated/{profiles,pairings.toml,aliases.toml}, \
				 Cargo config, tsconfig check, .env.Land* layers and .Sample \
				 fallbacks, land-config environment inventory/prefixes/aliases, \
				 exclusion mirrors .prettierignore/rustfmt.toml/settings.json, \
				 .gitignore env ignores, turbo.json coverage): \
				 run `Maintain Template` to regenerate, then `Maintain Template \
				 --Check` to confirm",
			))
		},

		Err(Each) => Err(format!("template projections: {Each}")),
	};

	match &Result {
		Ok(()) => {
			let _ = crate::Gate::Generation::At::Outcome_Cache::Record(
				&LandRoot,
				Check,
				"outcome",
				&Digest,
				Owner,
				&Generator(),
				&Config,
			);
		},

		Err(_) => {
			let _ = crate::Gate::Generation::At::Outcome_Cache::Invalidate(
				&LandRoot,
				Check,
				"outcome",
				&Digest,
				Owner,
				&Generator(),
				&Config,
			);
		},
	}

	Result
}

use std::path::Path;
