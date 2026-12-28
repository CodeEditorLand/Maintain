//! # Tools: the Rust-owned Tauri, build and NLS maintenance utilities
//!
//! ## Contract
//!
//! - Declares one bounded context per migrated script: `TauriSurface`
//!   (generator + validator for Mountain's Tauri ACL/CSP/MIME surface),
//!   `TauriScripts` (embedded-script tracking, template substitution and OXC
//!   syntax validation), `TauriGlobalAPI` (lazy global API policy),
//!   `TauriPatchBoundary` (vendored Tauri/Tao/Wry/plugin patch registry and
//!   helper-module wiring), `BuildConfig` (Cargo config/profile invariants and
//!   the single Tauri `beforeBuildCommand` owner), `NLS` (generated NLS
//!   artefact validation), `CoverageMatrix` (derived coverage summary tables)
//!   and `PruneIncremental` (the target cache cleanup engine behind the
//!   canonical `Maintain Clean` verb and the legacy `Tools PruneIncremental`
//!   entry point).
//! - `Verb::Enum`: the closed set of `Maintain Tools <Name>` operations.
//! - `Fn(<Verb>) -> Type<()>`: dispatch one operation; validators return exit
//!   code 1 on findings, utilities keep their original exit codes.
//! - `MUST` read structured inputs through the shared parsers: `serde_json` for
//!   JSON, `toml` for TOML, `syn` for Rust source and
//!   `Syntactic::TypeScript::Parse` (OXC) for JavaScript/TypeScript text.
//! - The static validators also expose `pub fn Check(Root:&Path) ->
//!   crate::Validate::Report::Report`, which the shared `Maintain Validate`
//!   harness registers; nothing here duplicates that harness.
//!
//! ## Limits
//!
//! - Does not execute JavaScript. The `ipc-protocol.js` transport lifecycle
//!   behaviour stays in Mountain's minimal Node test
//!   (`Element/Mountain/Test/App/TauriIPCTransport.test.mjs`) because it
//!   genuinely exercises JS; every static check lives in `TauriScripts`.
//! - `PruneIncremental` is the single cleanup engine that deletes target
//!   entries, and only with `--Apply`; `Maintain Clean` is its canonical CLI
//!   and `Tools PruneIncremental` remains as a compatibility entry point.
//!
//! Because: static analysis, derivation, code generation and validation belong
//! to Rust; the removed `Script/*.mjs` helpers were only ad-hoc entry points.

pub mod BuildConfig;

pub mod CoverageMatrix;

pub mod Derive;

pub mod NLS;

pub mod PruneIncremental;

pub mod TauriGlobalAPI;

pub mod TauriPatchBoundary;

pub mod TauriConfig;

pub mod TauriScripts;

pub mod TauriSurface;

/// The `Maintain Tools` operations, one per migrated utility.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum Verb {

	/// Generate or validate Mountain's Tauri security surface (ACL, CSP, MIME).
	#[command(name = "TauriSurface")]
	TauriSurface {
		/// The surface operation to run.
		#[command(subcommand)]
		Operation:crate::Tools::TauriSurface::Verb::Enum,
	},

	/// Check embedded Tauri runtime scripts: tracking, placeholders, OXC parse.
	#[command(name = "TauriScripts")]
	TauriScripts,

	/// Check the lazy Tauri global API policy.
	#[command(name = "TauriGlobalAPI")]
	TauriGlobalAPI,

	/// Check the vendored Tauri/Tao/Wry/plugin patch boundary registry.
	#[command(name = "TauriPatchBoundary")]
	TauriPatchBoundary,

	/// Check Land's Cargo/Tauri build configuration invariants.
	#[command(name = "BuildConfig")]
	BuildConfig,

	/// Validate generated Rest NLS artefacts.
	#[command(name = "NLS")]
	NLS {
		/// A translated message array to compare with the English defaults.
		#[arg(long = "Locale", alias = "locale")]
		Locale:Option<std::path::PathBuf>,

		/// Compiled output directories; omitted, every bundle under
		/// `Element/Rest/Target/Bundle` is discovered.
		#[arg(value_name = "OutDir")]
		Directories:Vec<std::path::PathBuf>,
	},

	/// Check or fix the derived tables of the VS Code API coverage matrix.
	#[command(name = "CoverageMatrix")]
	CoverageMatrix {
		/// Rewrite the derived summary tables from section 1.
		#[arg(long = "Fix", alias = "fix")]
		Fix:bool,

		/// Check another copy of the matrix file.
		#[arg(long = "Matrix", alias = "matrix")]
		Matrix:Option<std::path::PathBuf>,
	},

	/// Bound Cargo's per-feature-set incremental sessions (dry run by default).
	/// Prefer the canonical `Maintain Clean` verb for new callers.
	#[command(name = "PruneIncremental")]
	PruneIncremental {
		/// Delete the stale sessions instead of only reporting them.
		#[arg(long = "Apply", alias = "apply")]
		Apply:bool,

		/// Prune even while cargo/rustc/Maintain/Rest processes are running.
		#[arg(long = "Force", alias = "force")]
		Force:bool,

		/// Newest sessions to keep per crate.
		#[arg(long = "Keep", alias = "keep", default_value_t = 1)]
		Keep:usize,

		/// The target directory; defaults to `Target` under the Land root.
		#[arg(long = "TargetDir", alias = "target-dir")]
		TargetDir:Option<std::path::PathBuf>,
	},
}

/// Dispatch one `Tools` operation to the module that owns it.
///
/// # Errors
///
/// Returns `Runtime::Error::Enum` when the Land root cannot be resolved or an
/// operation reports a failure through the runtime error type. Validators
/// with findings exit the process with status 1 (matching the removed
/// scripts); `PruneIncremental` exits 2 when a build process is running and
/// `--Force` was not passed. The same engine backs `Maintain Clean`.
pub fn Fn(Operation:Verb) -> crate::Runtime::Error::Result::Type<()> {

	let Root = crate::Runtime::Root::Fn::Fn()?;

	match Operation {
		Verb::TauriSurface { Operation } => {
			// The Tauri surface cross-checks the reflected `tauriConfig` fact:
			// a generating run refreshes stale facts first; a check/verify run
			// is read-only and refuses stale facts with the regeneration
			// instruction.
			match &Operation {
				crate::Tools::TauriSurface::Verb::Enum::Generate {
					Check: true,
				} => {
					crate::Facts::Ensure::Check(&Root)
						.map_err(crate::Runtime::Error::Enum::Refused)?;
				},

				crate::Tools::TauriSurface::Verb::Enum::Generate {
					Check: false,
				} => {
					crate::Facts::Ensure::Auto(&Root)
						.map_err(crate::Runtime::Error::Enum::Refused)?;
				},

				_ => {
					crate::Facts::Ensure::Check(&Root)
						.map_err(crate::Runtime::Error::Enum::Refused)?;
				},
			}

			match crate::Tools::TauriSurface::Run(&Root, Operation) {
				Ok(0) => Ok(()),

				Ok(Code) => std::process::exit(Code),

				Err(Cause) => {
					eprintln!("error: {Cause}");

					std::process::exit(1);
				},
			}
		},

		Verb::TauriScripts => {
			let Code = crate::Tools::TauriScripts::Run(&Root);

			if Code != 0 {
				std::process::exit(Code);
			}

			Ok(())
		},

		Verb::TauriGlobalAPI => {
			let Code = crate::Tools::TauriGlobalAPI::Run(&Root);

			if Code != 0 {
				std::process::exit(Code);
			}

			Ok(())
		},

		Verb::TauriPatchBoundary => {
			let Code = crate::Tools::TauriPatchBoundary::Run(&Root);

			if Code != 0 {
				std::process::exit(Code);
			}

			Ok(())
		},

		Verb::BuildConfig => {
			let Code = crate::Tools::BuildConfig::Run(&Root);

			if Code != 0 {
				std::process::exit(Code);
			}

			Ok(())
		},

		Verb::NLS { Locale, Directories } => {
			let Code = crate::Tools::NLS::Run(&Root, Locale, Directories);

			if Code != 0 {
				std::process::exit(Code);
			}

			Ok(())
		},

		Verb::CoverageMatrix { Fix, Matrix } => {
			let Code = crate::Tools::CoverageMatrix::Run(&Root, Matrix, Fix);

			if Code != 0 {
				std::process::exit(Code);
			}

			Ok(())
		},

		Verb::PruneIncremental { Apply, Force, Keep, TargetDir } => {
			let Code = crate::Tools::PruneIncremental::Run(
				&Root, Apply, Force, Keep, TargetDir,
			)
			.map_err(crate::Runtime::Error::Enum::Refused)?;

			if Code != 0 {
				std::process::exit(Code);
			}

			Ok(())
		},
	}
}
