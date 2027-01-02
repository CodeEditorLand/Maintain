//! # Gate::Generation::At::TypeScript_Validity_Check_At: validate every generated `.ts` output through the shared tsrs gate at its real path
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Result<(), String>`: validate every generated `.ts`
//!   output in the generation ledger through the shared tsrs gate at its real
//!   path, including `.ts`/`.d.ts` files below a directory output.
//! - `Check(LandRoot, Ledger)` and `Check_Forced(LandRoot, Ledger, Force)`: the
//!   same over an explicit typed ledger view; `Check_Forced(..., true)` (or
//!   `LAND_TYPESCRIPT_VALIDITY_RECHECK=1`) bypasses the per-file outcome cache
//!   and rechecks every file.
//! - Every generated file is checked through the shared verification outcome
//!   ledger (`Cache`: namespace `maintain-typescript-validity`, stage
//!   `TypeScriptValidity`, slot = root-relative path, input = content SHA-256,
//!   generator = tsrs version + gate schema, configuration = tsrs version +
//!   nearest tsconfig digest + gate arguments schema): a recorded pass whose
//!   identity matches skips tsrs for that file; a miss reads the file, runs
//!   `Generator::TypeCheck::Gate` and records only a passing outcome; a failing
//!   recheck evicts any stale pass marker through the shared stage-cache
//!   manager and returns the first tsrs refusal. Unreadable files are skipped
//!   exactly as before; a disabled cache (`LAND_REACTOR_BUILD=0`) reruns every
//!   file without writing markers.
//! - Per-file outcomes are reported through `Hosted::Stage::Detail` as the
//!   `Maintain.TypeScriptValidity` stage with `Hit`/`Miss`/`Uncached`, the
//!   rebuild reason, input content digest and pass output digest.
//! - Refuses an empty generated TypeScript set: a ledger naming no generated
//!   `.ts` output or directory `.ts` file returns an error.
//!
//! ## Limits
//!
//! - The per-file key covers the file content, tsrs version/arguments and the
//!   nearest tsconfig; imported sibling files resolved by the compiler are not
//!   part of the key, so force a recheck after an external import change.
//! - A tsconfig edit invalidates the marker even though `TypeCheck::Gate`
//!   passes `--ignoreConfig`; this is conservative, never a stale hit.
//! - One leaf of `Gate::Generation::At`; the parent module owns the shared
//!   contract.

pub mod Cache;

/// Validate every generated `.ts` output in the generation ledger through the
/// shared tsrs gate at its real path, including `.ts`/`.d.ts` files below a
/// directory output.
///
/// # Errors
///
/// Returns the first tsrs refusal, naming the generated output, or an error
/// when the ledger names no TypeScript output at all.
pub fn Fn(LandRoot: &Path) -> Result<(), String> {
	Check(LandRoot, &crate::Registry::Ledger::Fn())
}

/// Validate every generated `.ts` output of an explicit ledger view through
/// the shared tsrs gate at its real path.
pub fn Check(
	LandRoot: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,
) -> Result<(), String> {
	Check_Forced(LandRoot, Ledger, false)
}

/// Validate every generated `.ts` output, optionally forcing a full recheck
/// that bypasses the per-file tsrs outcome cache.
pub fn Check_Forced(
	LandRoot: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,

	Force: bool,
) -> Result<(), String> {
	let Force = Force || Cache::Force_Recheck();

	let mut Checked = 0usize;

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		for Output in &Row.Outputs {
			let (Path, Section) = match Output.split_once('#') {
				Some((Path, Section)) => (Path, Some(Section)),

				None => (Output.as_str(), None),
			};

			if Section.is_some() {
				continue;
			}

			if Path.starts_with("Target/")
				|| Path.contains("/Target/")
				|| Path.contains('*')
			{
				continue;
			}

			let At = LandRoot.join(Path);

			if At.is_dir() {
				for File in Hosted::Walk::Files::Fn(&At, Some("ts")) {
					Check_File(LandRoot, &File, Force, &mut Checked)?;
				}

				continue;
			}

			if !Path.ends_with(".ts") {
				continue;
			}

			Check_File(LandRoot, &At, Force, &mut Checked)?;
		}
	}

	if Checked == 0 {
		return Err(String::from(
			"the generation ledger names no generated TypeScript output or \
			 directory `.ts` file",
		));
	}

	Ok(())
}

/// Check one generated file through the per-file tsrs outcome cache.
fn Check_File(
	LandRoot: &Path,

	File: &Path,

	Force: bool,

	Checked: &mut usize,
) -> Result<(), String> {
	let Ok(Digest) = Hosted::Digest::File::Fn(File) else {
		return Ok(());
	};

	let ((Outcome, Counted, Cache, Why, Input_Digest, Output_Digest), Measured) =
		Hosted::Stage::Measure(|| {
			let (Status, Why) = match Force {
				true => {
					(
						Hosted::Stage::Cache_Status::Uncached,
						Hosted::Stage::Why_Rebuilt::Always_Run,
					)
				},

				false => {
					match Cache::Probe(LandRoot, File, &Digest) {
						Ok(Probe) if Probe.Is_Hit() => {
							return (
								Ok(()),
								true,
								Hosted::Stage::Cache_Status::Hit,
								Hosted::Stage::Why_Rebuilt::Current,
								Some(Digest.clone()),
								Cache::Output_Digest(LandRoot, File),
							);
						},

						Ok(Probe) => (Probe.Cache(), Probe.Why()),

						Err(_) => {
							(
								Hosted::Stage::Cache_Status::Uncached,
								Hosted::Stage::Why_Rebuilt::Uncacheable,
							)
						},
					}
				},
			};

			let Ok(Text) = Hosted::Scan::File::Text(File) else {
				return (
					Ok(()),
					false,
					Status,
					Why,
					Some(Digest.clone()),
					None,
				);
			};

			let Relative = Hosted::Path::Relative_Or::Fn(LandRoot, File);

			let Result = ::Generator::TypeCheck::Gate(
				&format!("Gate {Relative}"),
				&Text,
				File,
			);

			let Output_Digest = match &Result {
				Ok(()) => {
					let _ = Cache::Record(LandRoot, File, &Digest);

					Cache::Output_Digest(LandRoot, File)
				},

				Err(_) => {
					let _ = Cache::Invalidate(LandRoot, File, &Digest);

					None
				},
			};

			(Result, true, Status, Why, Some(Digest.clone()), Output_Digest)
		});

	if Counted {
		let Detail = match &Outcome {
			Ok(()) => {
				let mut Detail = Hosted::Stage::Detail::New(Cache, Why);

				if let Some(Digest) = Input_Digest {
					Detail = Detail.With_Input(Digest);
				}

				if let Some(Digest) = Output_Digest {
					Detail = Detail.With_Output(Digest);
				}

				Detail
			},

			Err(_) => {
				let mut Detail = Hosted::Stage::Detail::New(
					Cache,
					Hosted::Stage::Why_Rebuilt::Unknown,
				)
				.With_Success(false);

				if let Some(Digest) = Input_Digest {
					Detail = Detail.With_Input(Digest);
				}

				Detail
			},
		};

		::Generator::Stage::Record(
			"Maintain.TypeScriptValidity",
			"Element/Maintain/Configuration/Source/Gate/Generation/At/TypeScript_Validity_Check_At.rs",
			Measured,
			Detail,
		);

		*Checked += 1;
	}

	Outcome
}

use std::path::Path;
