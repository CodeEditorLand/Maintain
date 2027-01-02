//! # Build::Package::Ledger: project packages into typed export-ledger rows
//!
//! ## Contract
//!
//! - `Project_Ledger(Root, Verify) -> Result<Ledger, String>`: find every
//!   package root below `Root` (a directory carrying `BUILD.json`), parse its
//!   typed `land.portable-package/v1` manifest, stamp `BUILD.json` and
//!   `SHA256SUMS.txt`, and return one `Ledger_Row` per package in sorted id
//!   order. `id` is the package path relative to `Root` with `/` separators.
//! - With `Verify` true, each row also carries the typed
//!   `Build::Package::Verify::Verify_Package` result: `verified`, its errors
//!   and warnings. Without it the projection only reads the manifest and stamps
//!   the two manifest files.
//! - `Write_Ledger(Out, &Ledger) -> Result<(), String>`: write the projection
//!   as pretty JSON with a trailing newline, UTF-8 without a BOM, creating the
//!   parent directory when needed.
//! - `MUST` refuse a root that is not a directory.
//! - `MUST NOT` descend into a package once its `BUILD.json` is found, so
//!   `app/` trees are never walked by the ledger scan.
//!
//! ## Limits
//!
//! - The projection is the machine row set an export-manifest generator
//!   (`build-export-manifest.mjs`) or a matrix status/index writer consumes.
//!   Curated fields such as attempt titles, runtime-verification summaries,
//!   `verifiedReady`, `pending`, `notYetBuilt` and `staleArtifacts` stay with
//!   that generator; the emitter does not invent them.
//! - A package with an unreadable or unparsable manifest still yields a row
//!   carrying the file stamp and the parse error, never a silent omission.

/// Project every package below `Root` into typed ledger rows.
pub fn Project_Ledger(Root: &Path, Verify: bool) -> Result<Ledger, String> {
	if !Root.is_dir() {
		return Err(format!(
			"ledger root is not a directory: {}",
			Root.display()
		));
	}

	let Root_Full = std::fs::canonicalize(Root).map_err(|Why| {
		format!("canonicalize ledger root {}: {Why}", Root.display())
	})?;

	let mut Packages: Vec<PathBuf> = Vec::new();

	Collect_Package_Roots(&Root_Full, &mut Packages)?;

	Packages.sort();

	let mut Artifacts: Vec<Ledger_Row> = Vec::with_capacity(Packages.len());

	for Package_Root in Packages {
		let Relative = Hosted::Path::Relative::Fn(&Root_Full, &Package_Root)
			.unwrap_or_default();

		let ID = match Relative.is_empty() {
			true => {
				Root_Full
					.file_name()
					.map(|Each| Each.to_string_lossy().into_owned())
					.unwrap_or_else(|| String::from("package"))
			},

			false => Relative,
		};

		let Manifest_Path = Package_Root.join(Manifest_File);

		let mut Errors: Vec<String> = Vec::new();

		let mut Warnings: Vec<String> = Vec::new();

		let mut Build_JSON: Option<File_Stamp> = None;

		let mut Identity: Option<Ledger_Identity> = None;

		let mut Counts: Option<Counts> = None;

		match Hosted::Digest::Stream::Read(&Manifest_Path) {
			Ok((Digest, Bytes)) => {
				Build_JSON = Some(File_Stamp {
					Bytes,

					SHA256: Digest.to_ascii_uppercase(),
				});

				let Parsed: Result<Package_Manifest, String> =
					std::fs::File::open(&Manifest_Path)
						.map_err(|Why| Why.to_string())
						.and_then(|Handle| {
							serde_json::from_reader::<_, Package_Manifest>(
								std::io::BufReader::new(Handle),
							)
							.map_err(|Why| Why.to_string())
						});

				match Parsed {
					Ok(Manifest) => {
						if Manifest.Schema != Schema_ID {
							Errors.push(format!(
								"BUILD.json schema '{}' != '{Schema_ID}'",
								Manifest.Schema
							));
						}

						if Manifest.Plan.is_none() {
							Warnings.push(String::from(
								"legacy manifest: plan metadata absent",
							));
						}

						Identity = Some(Ledger_Identity {
							Schema: Manifest.Schema.clone(),

							Created_At: Manifest.Created_At.clone(),

							Build_Kind: Manifest.Build_Kind.clone(),

							Source: Manifest.Source.clone(),

							Variant: Manifest.Variant.clone(),

							Flavor: Manifest.Flavor.clone(),

							Profile: Manifest.Profile.clone(),

							Target: Manifest.Target.clone(),

							Commit: Manifest.Commit.clone(),

							Host: Manifest.Host.clone(),

							Features: Manifest.Features.clone(),

							Executable_SHA256: Manifest
								.Executable_SHA256
								.clone(),

							HTTP_Entrypoint: Manifest.HTTP_Entrypoint.clone(),
						});

						Counts = Some(Manifest.Counts.clone());
					},

					Err(Why) => {
						Errors.push(format!("BUILD.json parse: {Why}"));
					},
				}
			},

			Err(Why) => {
				Errors.push(format!(
					"BUILD.json unreadable at {}: {Why}",
					Manifest_Path.display()
				));
			},
		}

		let Sums_Path = Package_Root.join(Sums_File);

		let mut Sums_Stream = Hosted::Digest::Stream::DigestStream::New();

		let mut Sums_Lines = 0u64;

		let Sums_Read =
			Hosted::Digest::Stream::Read_Chunks(&Sums_Path, |Chunk| {
				Sums_Stream.Update(Chunk);

				Sums_Lines +=
					Chunk.iter().filter(|Each| **Each == b'\n').count() as u64;

				Ok(())
			});

		let SHA256_Sums = match Sums_Read {
			Ok(Bytes) => {
				Some(Ledger_Sums {
					Bytes,

					SHA256: Sums_Stream.Finish().to_ascii_uppercase(),

					Lines: Sums_Lines,
				})
			},

			Err(_) => None,
		};

		let mut Verified: Option<bool> = None;

		if Verify {
			let Report =
				crate::Build::Package::Verify::Verify_Package(&Package_Root);

			Verified = Some(Report.Verified);

			Errors.extend(Report.Errors);

			Warnings.extend(Report.Warnings);
		}

		Artifacts.push(Ledger_Row {
			ID,

			Package_Path: Package_Root.display().to_string(),

			Identity,

			Counts,

			Build_JSON,

			SHA256_Sums,

			Verified,

			Errors,

			Warnings,
		});
	}

	Ok(Ledger {
		Schema: Ledger_Schema_ID.to_string(),

		Generated_At: chrono::Local::now()
			.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, false),

		Root: Root_Full.display().to_string(),

		Artifacts,
	})
}

/// Write one ledger projection as UTF-8 without BOM and a trailing newline.
pub fn Write_Ledger(Out: &Path, Projection: &Ledger) -> Result<(), String> {
	let mut Text = serde_json::to_string_pretty(Projection)
		.map_err(|Why| format!("render package ledger: {Why}"))?;

	Text.push('\n');

	Hosted::File::Writes::WriteChangedBytes::Fn(Out, Text.as_bytes()).map_err(
		|Why| format!("write package ledger {}: {Why}", Out.display()),
	)?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(Out);

	Ok(())
}

fn Collect_Package_Roots(
	At: &Path,

	Out: &mut Vec<PathBuf>,
) -> Result<(), String> {
	if At.join(Manifest_File).is_file() {
		Out.push(At.to_path_buf());

		return Ok(());
	}

	let Entries = std::fs::read_dir(At)
		.map_err(|Why| format!("read directory {}: {Why}", At.display()))?;

	let mut Paths: Vec<PathBuf> = Vec::new();

	for Entry in Entries {
		let Entry = Entry
			.map_err(|Why| format!("read directory {}: {Why}", At.display()))?;

		if Entry
			.file_type()
			.map_err(|Why| format!("stat {}: {Why}", Entry.path().display()))?
			.is_dir()
		{
			Paths.push(Entry.path());
		}
	}

	Paths.sort();

	for Path in Paths {
		Collect_Package_Roots(&Path, Out)?;
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use super::Schema::{
	Counts,
	File_Stamp,
	Ledger,
	Ledger_Identity,
	Ledger_Row,
	Ledger_Schema_ID,
	Ledger_Sums,
	Manifest_File,
	Package_Manifest,
	Schema_ID,
	Sums_File,
};
