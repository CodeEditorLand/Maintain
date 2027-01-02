//! # Build::Package::CLI: the `Maintain Build Package` subcommands
//!
//! ## Contract
//!
//! - `Verb::Enum`: `Stage --Profile <p> [--PackageRoot <dir>] [--BuiltRoot
//!   <dir>] [--ExePath <path>] [--LandRoot <root>]`, `Verify --PackageRoot
//!   <dir> [--JSON]`, `Probe --PackageRoot <dir> --VerifyReport <verify.json>
//!   [--JSON]` and `Ledger --Root <built-root> [--Out <file>] [--Verify]
//!   [--JSON]`.
//! - `Stage` resolves the canonical plan and environment with
//!   `Build::Resolution::Plan::Resolve::Fn`, then calls
//!   `Build::Package::Stage::Stage_Package` (derive -> cached incremental copy
//!   -> cached manifest/checksum emit or known-digest verify -> atomic
//!   `BUILD.json` + `SHA256SUMS.txt` -> verify) and prints the measured counts,
//!   hashes, verification result and written paths. It writes nothing when the
//!   plan, source, copy or verification is refused.
//! - `Verify` calls `Build::Package::Verify::Verify_Package`; `--JSON` prints
//!   the typed `land.package-verify/1` report for external verifiers. A failed
//!   verification returns `Enum::Refused` so the process exits non-zero.
//! - `Probe` calls `Build::Package::Probe::Probe_Package` with a captured
//!   `Verify --JSON` report, compares the packaged `BUILD.json` digest with
//!   `buildJson.sha256` and requires both the report and a fresh verification
//!   to pass; `--JSON` prints the typed `land.package-probe/1` report.
//! - `Ledger` calls `Build::Package::Ledger::Project_Ledger`; `--Out` writes
//!   the `land.package-ledger/1` projection and `--JSON` prints it. `--Verify`
//!   re-hashes each package for verified rows.
//! - `MUST` keep every schema, hash and path rule in the sibling modules; this
//!   file only maps clap arguments to them and prints results.
//!
//! ## Limits
//!
//! - Does not run a build; `Build::Package::Copy` materializes `app/` and the
//!   caller rebuilds Maintain before invoking a newly added subcommand.

/// The `Build Package` subcommands.
pub mod Verb {
	/// One package-manifest operation.
	#[derive(clap::Subcommand, Debug, Clone)]
	pub enum CLIVerbEnumType {
		/// Materialize, emit and verify one portable package for a profile.
		#[command(name = "Stage")]
		Stage {
			/// The build profile to stage.
			#[arg(long = "Profile", short = 'p', alias = "profile")]
			Profile: String,

			/// The explicit package root; defaults to
			/// `<BuiltRoot>/<Host>/<Plan.Staging>`.
			#[arg(long = "PackageRoot", alias = "packageroot")]
			Package_Root: Option<PathBuf>,

			/// The built-packages root; defaults to `<LandRoot>/built`.
			#[arg(long = "BuiltRoot", alias = "builtroot")]
			Built_Root: Option<PathBuf>,

			/// Override the packaged executable with an explicit path.
			#[arg(long = "ExePath", alias = "exepath")]
			Exe_Path: Option<PathBuf>,

			/// The Land checkout root used to resolve the canonical plan.
			#[arg(long = "LandRoot", alias = "landroot")]
			Land_Root: Option<PathBuf>,
		},

		/// Verify BUILD.json, SHA256SUMS.txt, counts and hashes.
		#[command(name = "Verify")]
		Verify {
			/// The package directory holding BUILD.json, app/ and
			/// SHA256SUMS.txt.
			#[arg(long = "PackageRoot", alias = "packageroot")]
			Package_Root: PathBuf,

			/// Print the typed verification report as JSON.
			#[arg(long = "JSON", alias = "json")]
			JSON: bool,
		},

		/// Compare the packaged manifest digest with a captured Verify --JSON
		/// report and require fresh verification.
		#[command(name = "Probe")]
		Probe {
			/// The package directory holding BUILD.json, app/ and
			/// SHA256SUMS.txt.
			#[arg(long = "PackageRoot", alias = "packageroot")]
			Package_Root: PathBuf,

			/// The captured `Maintain Build Package Verify --JSON` report
			/// file.
			#[arg(long = "VerifyReport", alias = "verifyreport")]
			Verify_Report: PathBuf,

			/// Print the typed probe report as JSON.
			#[arg(long = "JSON", alias = "json")]
			JSON: bool,
		},

		/// Project every package below a built root into ledger rows.
		#[command(name = "Ledger")]
		Ledger {
			/// The built root to scan for package roots carrying BUILD.json.
			#[arg(long = "Root", alias = "root")]
			Root: PathBuf,

			/// Write the ledger projection JSON to this path.
			#[arg(long = "Out", alias = "out")]
			Out: Option<PathBuf>,

			/// Re-hash every package and carry the verification result.
			#[arg(long = "Verify", alias = "verify")]
			Verify: bool,

			/// Print the ledger projection as JSON.
			#[arg(long = "JSON", alias = "json")]
			JSON: bool,
		},
	}

	use std::path::PathBuf;
}

/// Dispatch one `Build Package` subcommand.
pub fn Run(
	Command: &Verb::CLIVerbEnumType,

	Config: &crate::Configuration::MaintainConfigurationRow,
) -> ErrorResultType<()> {
	match Command {
		Verb::CLIVerbEnumType::Stage {
			Profile,

			Package_Root,

			Built_Root,

			Exe_Path,

			Land_Root,
		} => {
			let Root = match Land_Root {
				Some(Root) => Root.clone(),

				None => ::Runtime::Root::Fn::Fn()?,
			};

			let Context = crate::Build::Resolution::Plan::Resolve::Fn(
				&Root,
				Profile,
				&[],
				&[],
				Config,
			)
			.map_err(|Why| {
				RuntimeErrorEnum::Refused(format!(
					"resolve build plan for '{Profile}': {Why}"
				))
			})?;

			let Request = crate::Build::Package::Stage::Request {
				Requested: true,

				Package_Root: Package_Root.clone(),

				Built_Root: Built_Root.clone(),

				Exe_Path: Exe_Path.clone(),
			};

			let Outcome = crate::Build::Package::Stage::Stage_Package(
				&Root,
				&Context.Plan,
				&Context.Environment,
				&Request,
			)
			.map_err(RuntimeErrorEnum::Refused)?;

			let Manifest = &Outcome.Manifest;

			println!("PackageRoot: {}", Manifest.Package_Root);

			println!("AppRoot: {}", Manifest.App_Root);

			println!(
				"Counts: files={}, directories={}, bytes={}",
				Manifest.Counts.Files,
				Manifest.Counts.Directories,
				Manifest.Counts.Bytes
			);

			if let Some(Hash) = &Manifest.Executable_SHA256 {
				println!("Executable SHA-256: {Hash}");
			}

			println!("Node SHA-256: {}", Manifest.Node.SHA256);

			println!("Manifest SHA-256: {}", Outcome.Manifest_SHA256);

			println!(
				"Checksums: {} entries, SHA-256 {}",
				Outcome.Sums_Entries, Outcome.Sums_SHA256
			);

			println!("Verified: {}", Outcome.Verification.Verified);

			println!(
				"Wrote: {}",
				Path::new(&Manifest.Package_Root).join(Manifest_File).display()
			);

			println!(
				"Wrote: {}",
				Path::new(&Manifest.Package_Root).join(Sums_File).display()
			);

			Ok(())
		},

		Verb::CLIVerbEnumType::Verify { Package_Root, JSON } => {
			let Report =
				crate::Build::Package::Verify::Verify_Package(Package_Root);

			if *JSON {
				let Text =
					serde_json::to_string_pretty(&Report).map_err(|Why| {
						RuntimeErrorEnum::Refused(format!(
							"render verify report: {Why}"
						))
					})?;

				println!("{Text}");
			} else {
				println!("PackageRoot: {}", Report.Package_Root);

				println!(
					"Verified: {}",
					match Report.Verified {
						true => "true",

						false => "false",
					}
				);

				println!("Errors: {}", Report.Errors.len());

				for Error in &Report.Errors {
					println!("  error: {Error}");
				}

				for Warning in &Report.Warnings {
					println!("  warning: {Warning}");
				}

				if let Some(Counts) = &Report.Counts {
					println!(
						"Counts: files={} directories={} bytes={} match={}",
						Counts.Actual.Files,
						Counts.Actual.Directories,
						Counts.Actual.Bytes,
						Counts.Matched
					);
				}

				println!(
					"Checksums: entries={} checked={} bad={} missing={} \
					 unlisted={}",
					Report.Sums.Entries,
					Report.Sums.Checked,
					Report.Sums.Bad,
					Report.Sums.Missing,
					Report.Sums.Unlisted
				);
			}

			match Report.Verified {
				true => Ok(()),

				false => {
					Err(RuntimeErrorEnum::Refused(format!(
						"package verification failed with {} error(s) for {}",
						Report.Errors.len(),
						Report.Package_Root
					)))
				},
			}
		},

		Verb::CLIVerbEnumType::Probe { Package_Root, Verify_Report, JSON } => {
			let Text =
				Hosted::Scan::File::Text(Verify_Report).map_err(|Why| {
					RuntimeErrorEnum::Refused(format!(
						"read verify report {}: {Why}",
						Verify_Report.display()
					))
				})?;

			let Outcome = crate::Build::Package::Probe::Probe_Package(
				Package_Root,
				&Text,
			);

			if *JSON {
				let Text =
					serde_json::to_string_pretty(&Outcome).map_err(|Why| {
						RuntimeErrorEnum::Refused(format!(
							"render probe report: {Why}"
						))
					})?;

				println!("{Text}");
			} else {
				println!("PackageRoot: {}", Outcome.Package_Root);

				println!("Passed: {}", Outcome.Passed);

				println!(
					"Manifest SHA-256: {:?}",
					Outcome.Packaged_Manifest_SHA256
				);

				println!(
					"Reported SHA-256: {:?}",
					Outcome.Reported_Manifest_SHA256
				);

				println!(
					"Manifest digest matched: {}",
					Outcome.Manifest_Digest_Matched
				);

				println!("Findings: {}", Outcome.Findings.len());

				for Finding in &Outcome.Findings {
					println!("  finding: {Finding}");
				}
			}

			match Outcome.Passed {
				true => Ok(()),

				false => {
					Err(RuntimeErrorEnum::Refused(format!(
						"package probe failed with {} finding(s) for {}",
						Outcome.Findings.len(),
						Outcome.Package_Root
					)))
				},
			}
		},

		Verb::CLIVerbEnumType::Ledger { Root, Out, Verify, JSON } => {
			let Projection =
				crate::Build::Package::Ledger::Project_Ledger(Root, *Verify)
					.map_err(RuntimeErrorEnum::Refused)?;

			if let Some(Path_Out) = Out {
				crate::Build::Package::Ledger::Write_Ledger(
					Path_Out,
					&Projection,
				)
				.map_err(RuntimeErrorEnum::Refused)?;
			}

			if *JSON {
				let Text = serde_json::to_string_pretty(&Projection).map_err(
					|Why| {
						RuntimeErrorEnum::Refused(format!(
							"render package ledger: {Why}"
						))
					},
				)?;

				println!("{Text}");
			} else {
				println!("Ledger root: {}", Projection.Root);

				println!("Artifacts: {}", Projection.Artifacts.len());

				for Row in &Projection.Artifacts {
					let Profile = Row
						.Identity
						.as_ref()
						.map(|Each| Each.Profile.as_str())
						.unwrap_or("<unparsed>");

					println!(
						"  {} profile={} verified={:?} errors={}",
						Row.ID,
						Profile,
						Row.Verified,
						Row.Errors.len()
					);
				}

				if let Some(Path_Out) = Out {
					println!("Wrote: {}", Path_Out.display());
				}
			}

			Ok(())
		},
	}
}

use std::path::{Path, PathBuf};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use super::Schema::{Manifest_File, Sums_File};
