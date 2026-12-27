//! # Tools::PruneIncremental: bound Cargo's per-feature-set incremental sessions
//!
//! ## Contract
//!
//! - Dry run by default: reports stale sessions and removes nothing.
//! - `--Apply` deletes every session beyond the newest `--Keep` (default 1) per
//!   crate per profile under `<TargetDir>/<profile>/incremental`.
//! - Refuses while cargo/rustc/Maintain/Rest processes are running (exit 2)
//!   unless `--Force` is passed.
//! - Touches only `incremental/` session directories; `build/` variant
//!   artifacts and `.turbo` are left alone.
//!
//! ## Limits
//!
//! - Process detection uses `tasklist` on Windows and `ps` elsewhere; an
//!   unavailable process lister is treated as no active build.
//! - `--TargetDir` resolves relative to the Land root, defaulting to `Target`.
//!
//! Because: Cargo never garbage-collects sessions of other feature/metadata
//! hashes, and one `LibraryMountain-*` session can be several GiB.

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
	process::Command,
	time::UNIX_EPOCH,
};

/// Run the incremental-session pruner; returns the process exit code.
///
/// # Errors
///
/// Returns a message when the target directory cannot be read.
pub fn Run(
	Root:&Path,
	Apply:bool,
	Force:bool,
	Keep:usize,
	TargetDir:Option<PathBuf>,
) -> Result<i32, String> {
	let Keep = Keep.max(1);

	let TargetDir = match TargetDir {
		Some(Path) => {
			if Path.is_absolute() {
				Path
			} else {
				Root.join(Path)
			}
		},

		None => Root.join("Target"),
	};

	if !TargetDir.exists() {
		eprintln!("Target directory not found: {}", TargetDir.display());

		return Ok(1);
	}

	let Active = ActiveProcesses();

	if !Active.is_empty() && !Force {
		let mut Unique = Active.clone();

		Unique.sort();

		Unique.dedup();

		eprintln!(
			"Refusing to prune while build processes are running ({}). Wait for the build to finish, or pass --force if you are sure.",
			Unique.join(", ")
		);

		return Ok(2);
	}

	let Entries = std::fs::read_dir(&TargetDir)
		.map_err(|Cause| format!("{}: {Cause}", TargetDir.display()))?;

	let mut Profiles = Vec::new();

	for Entry in Entries.filter_map(|Each| Each.ok()) {
		let IsDirectory =
			Entry.file_type().map(|Each| Each.is_dir()).unwrap_or(false);

		if IsDirectory && Entry.path().join("incremental").exists() {
			Profiles.push(Entry.file_name().to_string_lossy().to_string());
		}
	}

	Profiles.sort();

	if Profiles.is_empty() {
		println!(
			"No <profile>/incremental directories under {}",
			TargetDir.display()
		);

		return Ok(0);
	}

	let SessionPattern =
		regex::Regex::new(r"^(.*)-([0-9a-z]{8,})-([a-z0-9_]+)$")
			.expect("session pattern regex is valid");

	let mut Reclaimable:u64 = 0;

	let mut Removed = 0usize;

	let Mode = match Apply {
		true => "PRUNE",

		false => "DRY-RUN",
	};

	for Profile in &Profiles {
		let Incremental = TargetDir.join(Profile).join("incremental");

		let Ok(Entries) = std::fs::read_dir(&Incremental) else {
			continue;
		};

		let mut Groups:BTreeMap<String, Vec<Session>> = BTreeMap::new();

		for Entry in Entries.filter_map(|Each| Each.ok()) {
			let IsDirectory =
				Entry.file_type().map(|Each| Each.is_dir()).unwrap_or(false);

			if !IsDirectory {
				continue;
			}

			let Full = Entry.path();

			let Name = Entry.file_name().to_string_lossy().to_string();

			let (Crate, ModeName) = match SessionPattern.captures(&Name) {
				Some(Capture) => {
					(Capture[1].to_string(), Capture[3].to_string())
				},

				None => (Name.clone(), "?".to_string()),
			};

			let Mtime = std::fs::metadata(&Full)
				.and_then(|Each| Each.modified())
				.ok()
				.and_then(|Each| Each.duration_since(UNIX_EPOCH).ok())
				.map(|Each| Each.as_millis())
				.unwrap_or(0);

			Groups.entry(Crate).or_default().push(Session {
				Full,

				Name,

				Mtime,

				ModeName,
			});
		}

		let mut Candidates:Vec<Candidate> = Vec::new();

		for (Crate, mut Sessions) in Groups {
			Sessions.sort_by(|Left, Right| Right.Mtime.cmp(&Left.Mtime));

			for Session in Sessions.into_iter().skip(Keep) {
				let Bytes = DirBytes(&Session.Full);

				Candidates.push(Candidate {
					Full:Session.Full,

					Name:Session.Name,

					Mtime:Session.Mtime,

					ModeName:Session.ModeName,

					Crate:Crate.clone(),

					Bytes,
				});
			}
		}

		if Candidates.is_empty() {
			continue;
		}

		Candidates.sort_by(|Left, Right| Right.Bytes.cmp(&Left.Bytes));

		let ProfileBytes:u64 = Candidates.iter().map(|Each| Each.Bytes).sum();

		Reclaimable += ProfileBytes;

		println!(
			"\n[{Mode}] {Profile}/incremental: {} stale session(s), {:.1} MiB reclaimable (keep newest {Keep} per crate)",
			Candidates.len(),
			MiB(ProfileBytes)
		);

		for Item in Candidates.iter().take(12) {
			println!(
				"  {:>8} MiB  {}  {}  ({})",
				format!("{:.1}", MiB(Item.Bytes)),
				Item.Crate,
				Item.Name,
				Item.ModeName
			);

			if Apply {
				match std::fs::remove_dir_all(&Item.Full) {
					Ok(()) => {
						Removed += 1;
					},

					Err(Cause) => {
						eprintln!(
							"  failed to remove {}: {Cause}",
							Item.Full.display()
						);
					},
				}
			}
		}

		if Candidates.len() > 12 {
			println!("  ... and {} more", Candidates.len() - 12);
		}
	}

	let mut Line = format!(
		"\n{Mode}: {:.1} MiB reclaimable across {}",
		MiB(Reclaimable),
		Profiles.join(", ")
	);

	if Apply {
		Line.push_str(&format!("; removed {Removed} session(s)"));
	} else {
		Line.push_str("; pass --apply to delete");
	}

	println!("{Line}");

	Ok(0)
}

/// One incremental session directory.
struct Session {
	Full:PathBuf,

	Name:String,

	Mtime:u128,

	ModeName:String,
}

/// One stale session candidate with its measured size.
struct Candidate {
	Full:PathBuf,

	Name:String,

	Mtime:u128,

	ModeName:String,

	Crate:String,

	Bytes:u64,
}

/// Bytes as MiB.
fn MiB(Bytes:u64) -> f64 { Bytes as f64 / 1024.0 / 1024.0 }

/// Recursively sum file sizes below `Path`, skipping vanished entries.
fn DirBytes(Path:&Path) -> u64 {
	let mut Total = 0u64;

	let mut Stack:Vec<PathBuf> = vec![Path.to_path_buf()];

	while let Some(Current) = Stack.pop() {
		let Ok(Entries) = std::fs::read_dir(&Current) else {
			continue;
		};

		for Entry in Entries.filter_map(|Each| Each.ok()) {
			let Full = Entry.path();

			let IsDirectory =
				Entry.file_type().map(|Each| Each.is_dir()).unwrap_or(false);

			if IsDirectory {
				Stack.push(Full);
			} else if let Ok(Metadata) = std::fs::metadata(&Full) {
				Total += Metadata.len();
			}
		}
	}

	Total
}

/// Names of running build processes this pruner must not race.
#[cfg(windows)]
fn ActiveProcesses() -> Vec<String> {
	use std::os::windows::process::CommandExt;

	let Ok(Output) = Command::new("tasklist")
		.args(["/FO", "CSV", "/NH"])
		.creation_flags(0x0800_0000)
		.output()
	else {
		return Vec::new();
	};

	let Text = String::from_utf8_lossy(&Output.stdout);

	let Watched = ["cargo.exe", "rustc.exe", "maintain.exe", "rest.exe"];

	Text.lines()
		.filter_map(|Line| {
			let Rest = Line.trim().strip_prefix('"')?;

			let End = Rest.find('"')?;

			let Name = Rest[..End].to_lowercase();

			Watched.contains(&Name.as_str()).then_some(Name)
		})
		.collect()
}

/// Names of running build processes this pruner must not race.
#[cfg(not(windows))]
fn ActiveProcesses() -> Vec<String> {
	let Ok(Output) = Command::new("ps").args(["-A", "-o", "comm="]).output()
	else {
		return Vec::new();
	};

	let Text = String::from_utf8_lossy(&Output.stdout);

	let Watched = ["cargo", "rustc", "Maintain", "Rest"];

	Text.lines()
		.map(|Line| Line.trim().rsplit('/').next().unwrap_or("").to_string())
		.filter(|Name| Watched.contains(&Name.as_str()))
		.collect()
}

#[cfg(test)]
#[path = "PruneIncremental/Tests.rs"]
mod Tests;
