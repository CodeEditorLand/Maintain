//! # Tools: the Rust-owned Tauri, build and NLS maintenance utilities
//!
//! ## Contract
//!
//! - Declares the Maintain-side adapters: `TauriSurface` (generator + validator
//!   for Mountain's Tauri ACL/CSP/MIME surface), `TauriPatchBoundary` (vendored
//!   Tauri/Tao/Wry/plugin patch registry and helper-module wiring) and `Derive`
//!   (the derivation adapters over the pure tool validators). The pure
//!   utilities `BuildConfig`, `CoverageMatrix`, `NLS`, `PruneIncremental`,
//!   `TauriConfig`, `TauriGlobalAPI` and `TauriScripts` live in the `ToolsCore`
//!   leaf crate and are reached through the external crate path
//!   `::ToolsCore::<Module>`.
//! - `Verb::Enum`: the closed set of `Maintain Tools <Name>` operations.
//! - `Fn(<Verb>) -> Type<()>`: dispatch one operation; validators return exit
//!   code 1 on findings, utilities keep their original exit codes.
//! - `MUST` read structured inputs through the `ToolsCore` leaf's shared
//!   parsers: `serde_json` for JSON, `toml` for TOML and
//!   `Syntactic::TypeScript::Parse` (OXC) for JavaScript/TypeScript text; the
//!   adapters here do not reimplement parsing.
//! - The static validators also expose `pub fn Check(Root:&Path) ->
//!   ::ValidateModel::Report::Report`, which the shared `Maintain Validate`
//!   harness registers; nothing here duplicates that harness.
//!
//! ## Limits
//!
//! - Does not execute JavaScript. The `ipc-protocol.js` transport lifecycle
//!   behaviour stays in Mountain's minimal Node test
//!   (`Element/Mountain/Test/App/TauriIPCTransport.test.mjs`) because it
//!   genuinely exercises JS; every static check lives in `TauriScripts`.
//! - `ToolsCore::PruneIncremental` is the single cleanup engine that deletes
//!   target entries, and only with `--Apply`; `Maintain Clean` is its only CLI.
//!
//! Because: static analysis, derivation, code generation and validation belong
//! to Rust; the removed `Script/*.mjs` helpers were only ad-hoc entry points.

pub mod Derive;

pub mod TauriPatchBoundary;

pub mod TauriSurface;

/// The `Maintain Tools` operations, one per migrated utility.
#[derive(clap::Subcommand, Debug, Clone)]
pub enum Verb {
	/// Generate or validate Mountain's Tauri security surface (ACL, CSP, MIME).
	#[command(name = "TauriSurface")]
	TauriSurface {
		/// The surface operation to run.
		#[command(subcommand)]
		Operation: crate::Tools::TauriSurface::Verb::TauriSurfaceVerbEnum,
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
		Locale: Option<std::path::PathBuf>,

		/// Compiled output directories; omitted, every bundle under
		/// `Element/Rest/Target/Bundle` is discovered.
		#[arg(value_name = "OutDir")]
		Directories: Vec<std::path::PathBuf>,
	},

	/// Check or fix the derived tables of the VS Code API coverage matrix.
	#[command(name = "CoverageMatrix")]
	CoverageMatrix {
		/// Rewrite the derived summary tables and the fact/certificate-derived
		/// section 6 gap register.
		#[arg(long = "Fix", alias = "fix")]
		Fix: bool,

		/// Check another copy of the matrix file.
		#[arg(long = "Matrix", alias = "matrix")]
		Matrix: Option<std::path::PathBuf>,
	},
}

/// Dispatch one `Tools` operation to the module that owns it.
///
/// # Errors
///
/// Returns `Generator::Runtime::Error::Enum` when the Land root cannot be
/// resolved or an operation reports a failure through the runtime error type.
/// Validators with findings exit the process with status 1 (matching the
/// removed scripts). Target cache cleanup is only reachable through `Maintain
/// Clean`.
pub fn Fn(
	Operation: Verb,
) -> ::Generator::Runtime::Error::Result::ErrorResultType<()> {
	let Root = ::Runtime::Root::Fn::Fn()?;

	match Operation {
		Verb::TauriSurface { Operation } => {
			// The Tauri surface cross-checks the reflected `tauriConfig` fact:
			// a generating run refreshes stale facts first; a check/verify run
			// is read-only and refuses stale facts with the regeneration
			// instruction.
			match &Operation {
				crate::Tools::TauriSurface::Verb::TauriSurfaceVerbEnum::Generate {
					Check: true,
				} => {
					::Facts::Ensure::Check(&Root)
						.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;
				},

				crate::Tools::TauriSurface::Verb::TauriSurfaceVerbEnum::Generate {
					Check: false,
				} => {
					::Facts::Ensure::Auto(&Root)
						.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;
				},

				_ => {
					::Facts::Ensure::Check(&Root)
						.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;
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
			let Code = ::ToolsCore::TauriScripts::Run(&Root);

			if Code != 0 {
				std::process::exit(Code);
			}

			Ok(())
		},

		Verb::TauriGlobalAPI => {
			let Code = ::ToolsCore::TauriGlobalAPI::Run(&Root);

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
			let Code = ::ToolsCore::BuildConfig::Run(&Root);

			if Code != 0 {
				std::process::exit(Code);
			}

			Ok(())
		},

		Verb::NLS { Locale, Directories } => {
			let Code = ::ToolsCore::NLS::Run(&Root, Locale, Directories);

			if Code != 0 {
				std::process::exit(Code);
			}

			Ok(())
		},

		Verb::CoverageMatrix { Fix, Matrix } => {
			let Core = super::FeatureCore::Derive::Fn(&Root)
				.map_err(|Why| format!("FeatureCore derive: {Why}"))?;

			let Service_Plan = super::FeatureCore::ServicePlan::Rows(&Core);

			let Code = ::ToolsCore::CoverageMatrix::Run_With_Core(&Root, Matrix, Fix, &Core, &Service_Plan);

			if Code != 0 {
				std::process::exit(Code);
			}

			Ok(())
		},
	}
}
