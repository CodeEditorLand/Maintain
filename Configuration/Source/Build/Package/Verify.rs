//! # Build::Package::Verify: verify one portable package directory
//!
//! ## Contract
//!
//! - `Verify_Package(Package_Root) -> Verify_Report`: read `BUILD.json`, parse
//!   the typed `land.portable-package/v1` schema, measure `app/` counts, hash
//!   the packaged executable and node executable, and verify `SHA256SUMS.txt`:
//!   UTF-8 without BOM, `<64 hex>  <relative path>` lines, no duplicates, every
//!   entry's file exists and re-hashes to the recorded digest, and the listed
//!   paths cover `BUILD.json` plus every file under `app/` with no unlisted or
//!   extra path. `Verified` is true only when `Errors` is empty.
//! - `Verify_Package_Known(Package_Root, Known) -> Verify_Report`: the same
//!   checks and report using the caller's known lowercase app-file digests (the
//!   `Build::Package::Stage` copy probe rows) for `app/` entries, the
//!   executable and node instead of re-reading those bytes; `BUILD.json`,
//!   `SHA256SUMS.txt`, counts and coverage are still read and checked exactly
//!   as `Verify_Package` does. A path absent from `Known` falls back to hashing
//!   the file from disk, so the report is identical to a fresh verify when the
//!   rows match the bytes on disk.
//! - Reports declared versus actual `counts`, `exe` and `node` hash checks,
//!   checksum statistics and sample failures in the typed
//!   `land.package-verify/1` report; `--JSON` prints this report for
//!   `verify-package.mjs` and export-ledger consumers.
//! - An unsorted checksum file is a warning, not an error: content integrity
//!   still holds, while canonical order is the emitter's determinism rule.
//! - `MUST NOT` write any file; verification is read-only.
//!
//! ## Limits
//!
//! - `Verify_Package` re-hashes every listed file, so verifying a full product
//!   package reads its bytes once; `Verify_Package_Known` reuses the caller's
//!   known lowercase app digests instead of re-reading those bytes. Neither
//!   launches or smoke-tests the package.
//! - A package that predates the plan migration parses with a warning for the
//!   absent `plan` projection; it is not refused for that alone.

/// Verify one package directory and return the typed report.
pub fn Verify_Package(Package_Root: &Path) -> Verify_Report {
	Verify_Package_With(Package_Root, None)
}

/// Verify one package directory using known lowercase app-file digests for
/// `app/` entries instead of re-reading those bytes.
pub(super) fn Verify_Package_Known(
	Package_Root: &Path,

	Known: &BBTreeMap<String, String>,
) -> Verify_Report {
	Verify_Package_With(Package_Root, Some(Known))
}

fn Verify_Package_With(
	Package_Root: &Path,

	Known: Option<&BBTreeMap<String, String>>,
) -> Verify_Report {
	let Root_Text = Package_Root.display().to_string();

	let mut Errors: Vec<String> = Vec::new();

	let mut Warnings: Vec<String> = Vec::new();

	let Manifest_Path = Package_Root.join(Manifest_File);

	let mut Build_JSON: Option<File_Stamp> = None;

	let mut Manifest: Option<Package_Manifest> = None;

	match Hosted::Digest::Stream::Read(&Manifest_Path) {
		Ok((Digest, Bytes)) => {
			Build_JSON =
				Some(File_Stamp { Bytes, SHA256: Digest.to_ascii_uppercase() });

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
				Ok(Parsed) => {
					if Parsed.Schema != Schema_ID {
						Errors.push(format!(
							"BUILD.json schema '{}' != '{Schema_ID}'",
							Parsed.Schema
						));
					}

					Manifest = Some(Parsed);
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

	let mut Identity: Option<Verify_Identity> = None;

	let mut Counts_Check: Option<Verify_Counts> = None;

	let mut Exe_Check = Verify_Hash_Check::default();

	let mut Node_Check = Verify_Hash_Check::default();

	if let Some(Manifest) = &Manifest {
		Identity = Some(Verify_Identity {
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

			Executable_SHA256: Manifest.Executable_SHA256.clone(),

			HTTP_Entrypoint: Manifest.HTTP_Entrypoint.clone(),
		});

		if Manifest.Plan.is_none() {
			Warnings
				.push(String::from("legacy manifest: plan metadata absent"));
		}

		let App_Root = Package_Root.join("app");

		match crate::Build::Package::Checksum::Count(&App_Root) {
			Ok(Actual) => {
				let Matched = Actual == Manifest.Counts;

				if !Matched {
					Errors.push(format!(
						"counts mismatch: declared files={} directories={} \
						 bytes={}, actual files={} directories={} bytes={}",
						Manifest.Counts.Files,
						Manifest.Counts.Directories,
						Manifest.Counts.Bytes,
						Actual.Files,
						Actual.Directories,
						Actual.Bytes
					));
				}

				Counts_Check = Some(Verify_Counts {
					Declared: Manifest.Counts.clone(),

					Actual,

					Matched,
				});
			},

			Err(Why) => {
				Errors.push(format!("counts unreadable: {Why}"));
			},
		}

		match &Manifest.Executable {
			Some(Executable) => {
				let Exe_Path = App_Root.join(&Executable.Name);

				let Actual =
					Known_Hash(&Exe_Path, &Executable.Name, Known).ok();

				let Declared = Manifest
					.Executable_SHA256
					.clone()
					.or_else(|| Some(Executable.SHA256.clone()));

				let Matched = match &Actual {
					Some(Actual_Hash) => {
						Declared
							.as_deref()
							.map(|Each| Each.eq_ignore_ascii_case(Actual_Hash))
							.unwrap_or(false)
							&& Executable
								.SHA256
								.eq_ignore_ascii_case(Actual_Hash)
					},

					None => false,
				};

				match &Actual {
					None => {
						Errors.push(format!(
							"executable unreadable: {}",
							Exe_Path.display()
						));
					},

					Some(_) if !Matched => {
						Errors.push(format!(
							"exe hash mismatch: declared {Declared:?}, actual \
							 {Actual:?}"
						));
					},

					Some(_) => {},
				}

				Exe_Check = Verify_Hash_Check { Declared, Actual, Matched };
			},

			None => {
				let Matched = Manifest.Executable_SHA256.is_none();

				if !Matched {
					Errors.push(String::from(
						"exeSha256 is present without an exe record",
					));
				}

				Exe_Check = Verify_Hash_Check {
					Declared: Manifest.Executable_SHA256.clone(),

					Actual: None,

					Matched,
				};
			},
		}

		let Node_Path = App_Root.join(&Manifest.Node.Name);

		let Node_Actual =
			Known_Hash(&Node_Path, &Manifest.Node.Name, Known).ok();

		let Node_Matched = Node_Actual
			.as_deref()
			.map(|Actual| Actual.eq_ignore_ascii_case(&Manifest.Node.SHA256))
			.unwrap_or(false);

		match &Node_Actual {
			None => {
				Errors.push(format!(
					"node executable unreadable: {}",
					Node_Path.display()
				));
			},

			Some(Actual) if !Node_Matched => {
				Errors.push(format!(
					"node hash mismatch: declared {}, actual {Actual}",
					Manifest.Node.SHA256
				));
			},

			Some(_) => {},
		}

		Node_Check = Verify_Hash_Check {
			Declared: Some(Manifest.Node.SHA256.clone()),

			Actual: Node_Actual,

			Matched: Node_Matched,
		};
	}

	let mut Sums = Verify_Sums::default();

	let Sums_Path = Package_Root.join(Sums_File);

	match std::fs::read(&Sums_Path) {
		Ok(Bytes) => {
			Sums.Exists = true;

			Sums.Bytes = Bytes.len() as u64;

			Sums.SHA256 = Some(crate::Build::Package::Checksum::Digest(&Bytes));

			let Has_Bom = Bytes.starts_with(&[0xEF, 0xBB, 0xBF]);

			Sums.UTF_No_BOM = !Has_Bom;

			if Has_Bom {
				Errors.push(String::from(
					"SHA256SUMS.txt has a UTF-8 BOM; the canonical file is \
					 UTF-8 without BOM",
				));
			}

			match std::str::from_utf8(match Has_Bom {
				true => &Bytes[3..],

				false => &Bytes[..],
			}) {
				Ok(Text) => {
					let Parsed = crate::Build::Package::Checksum::Parse(Text);

					Sums.Lines = Parsed.Lines;

					Sums.Entries = Parsed.Rows.len() as u64;

					Sums.Malformed = Parsed.Malformed_Count;

					Sums.Duplicate = Parsed.Duplicate_Count;

					Sums.Sorted = Parsed.Sorted;

					Sums.Malformed_Samples = Parsed.Malformed.clone();

					Sums.Duplicate_Samples = Parsed.Duplicates.clone();

					if !Parsed.Sorted {
						Warnings.push(String::from(
							"SHA256SUMS.txt entries are not in canonical sorted \
							 path order",
						));
					}

					if Parsed.Malformed_Count > 0 {
						Errors.push(format!(
							"SHA256SUMS.txt: {} malformed line(s): {}",
							Parsed.Malformed_Count,
							Parsed.Malformed.join(" | ")
						));
					}

					if Parsed.Duplicate_Count > 0 {
						Errors.push(format!(
							"SHA256SUMS.txt: {} duplicate path(s): {}",
							Parsed.Duplicate_Count,
							Parsed.Duplicates.join(", ")
						));
					}

					let mut Listed: BBTreeSet<String> = BBTreeSet::new();

					for Row in &Parsed.Rows {
						Listed.insert(Row.Path.clone());

						let Absolute = Package_Root.join(&Row.Path);

						let Meta = match std::fs::metadata(&Absolute) {
							Ok(Meta) if Meta.is_file() => Meta,

							_ => {
								Sums.Missing += 1;

								if Sums.Missing_Samples.len() < 10 {
									Sums.Missing_Samples.push(Row.Path.clone());
								}

								continue;
							},
						};

						let App_Relative =
							Row.Path.strip_prefix("app/").unwrap_or("");

						match Known_Hash(&Absolute, App_Relative, Known) {
							Ok(Actual) => {
								Sums.Checked += 1;

								Sums.Bytes_Verified += Meta.len();

								if !Actual.eq_ignore_ascii_case(&Row.SHA256) {
									Sums.Bad += 1;

									if Sums.Bad_Samples.len() < 10 {
										Sums.Bad_Samples.push(format!(
											"{}: expected {}, actual {Actual}",
											Row.Path, Row.SHA256
										));
									}
								}
							},

							Err(_) => {
								Sums.Unreadable += 1;

								if Sums.Missing_Samples.len() < 10 {
									Sums.Missing_Samples.push(format!(
										"{} (unreadable)",
										Row.Path
									));
								}
							},
						}
					}

					if Sums.Missing > 0 {
						Errors.push(format!(
							"SHA256SUMS.txt: {} missing file(s): {}",
							Sums.Missing,
							Sums.Missing_Samples.join(", ")
						));
					}

					if Sums.Unreadable > 0 {
						Errors.push(format!(
							"SHA256SUMS.txt: {} unreadable file(s)",
							Sums.Unreadable
						));
					}

					if Sums.Bad > 0 {
						Errors.push(format!(
							"SHA256SUMS.txt: {} hash mismatch(es): {}",
							Sums.Bad,
							Sums.Bad_Samples.join("; ")
						));
					}

					match crate::Build::Package::Checksum::Collect_Coverage(
						Package_Root,
					) {
						Ok(Expected) => {
							let Expected_Set: BBTreeSet<String> =
								Expected.iter().cloned().collect();

							for Path in Expected {
								if !Listed.contains(&Path) {
									Sums.Unlisted += 1;

									if Sums.Unlisted_Samples.len() < 10 {
										Sums.Unlisted_Samples.push(Path);
									}
								}
							}

							for Path in &Listed {
								if !Expected_Set.contains(Path) {
									Sums.Extra += 1;

									if Sums.Missing_Samples.len() < 10 {
										Sums.Missing_Samples
											.push(format!("{Path} (extra)"));
									}
								}
							}

							if Sums.Unlisted > 0 {
								Errors.push(format!(
									"SHA256SUMS.txt: {} file(s) under app/ not \
									 listed: {}",
									Sums.Unlisted,
									Sums.Unlisted_Samples.join(", ")
								));
							}

							if Sums.Extra > 0 {
								Errors.push(format!(
									"SHA256SUMS.txt: {} listed path(s) outside \
									 BUILD.json and app/",
									Sums.Extra
								));
							}
						},

						Err(Why) => {
							Errors.push(format!("coverage unreadable: {Why}"));
						},
					}
				},

				Err(Why) => {
					Errors.push(format!("SHA256SUMS.txt is not UTF-8: {Why}"));
				},
			}
		},

		Err(Why) => {
			Errors.push(format!(
				"SHA256SUMS.txt unreadable at {}: {Why}",
				Sums_Path.display()
			));
		},
	}

	let Verified = Errors.is_empty();

	Verify_Report {
		Schema: Verify_Schema_ID.to_string(),

		Package_Root: Root_Text,

		Verified,

		Errors,

		Warnings,

		Identity,

		Build_JSON,

		Counts: Counts_Check,

		Executable: Exe_Check,

		Node: Node_Check,

		Sums,
	}
}

/// Hash one package file, using the known lowercase app digest when present.
fn Known_Hash(
	At: &Path,

	App_Relative: &str,

	Known: Option<&BBTreeMap<String, String>>,
) -> Result<String, String> {
	if let Some(Known) = Known {
		if let Some(SHA) = Known.get(App_Relative) {
			return Ok(SHA.to_ascii_uppercase());
		}
	}

	crate::Build::Package::Checksum::Hash_File(At)
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::Schema::{
	File_Stamp,
	Manifest_File,
	Package_Manifest,
	Schema_ID,
	Sums_File,
	Verify_Counts,
	Verify_Hash_Check,
	Verify_Identity,
	Verify_Report,
	Verify_Schema_ID,
	Verify_Sums,
};
