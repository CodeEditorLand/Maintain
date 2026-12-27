//! Unit tests for `Tools::PruneIncremental`.

use std::path::{Path, PathBuf};

use super::Run;

fn TempDirectory(Name:&str) -> PathBuf {
	let Stamp = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Each| Each.as_nanos())
		.unwrap_or(0);

	let Directory = std::env::temp_dir().join(format!(
		"land-prune-incremental-{Name}-{}-{Stamp}",
		std::process::id()
	));

	std::fs::create_dir_all(&Directory).expect("create temp directory");

	Directory
}

#[test]
fn MissingTargetDirectoryReturnsOne() {
	let Root = TempDirectory("missing");

	let Code = Run(&Root, false, true, 1, Some(Root.join("NoSuchTarget")))
		.expect("run");

	assert_eq!(Code, 1);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn DryRunKeepsEverySessionAndApplyRemovesStaleOnes() {
	let Root = TempDirectory("apply");

	let Incremental = Root.join("Target").join("debug").join("incremental");

	std::fs::create_dir_all(&Incremental).expect("create incremental");

	let Older = Incremental.join("LibraryMountain-aaaaaaaa-debug");

	let Newer = Incremental.join("LibraryMountain-bbbbbbbb-debug");

	std::fs::create_dir_all(&Older).expect("create older");

	std::fs::write(Older.join("session.bin"), vec![0u8; 2048])
		.expect("write older");

	std::thread::sleep(std::time::Duration::from_millis(30));

	std::fs::create_dir_all(&Newer).expect("create newer");

	std::fs::write(Newer.join("session.bin"), vec![0u8; 1024])
		.expect("write newer");

	// Dry run removes nothing.
	let Code = Run(&Root, false, true, 1, None).expect("dry run");

	assert_eq!(Code, 0);

	assert!(Older.exists());

	assert!(Newer.exists());

	// Apply keeps the newest session per crate and removes the older one.
	let Code = Run(&Root, true, true, 1, None).expect("apply");

	assert_eq!(Code, 0);

	assert!(!Older.exists());

	assert!(Newer.exists());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SessionPatternSplitsCrateHashAndMode() {
	let Pattern = regex::Regex::new(r"^(.*)-([0-9a-z]{8,})-([a-z0-9_]+)$")
		.expect("regex");

	let Capture =
		Pattern.captures("LibraryMountain-0123abcd-debug").expect("match");

	assert_eq!(&Capture[1], "LibraryMountain");

	assert_eq!(&Capture[2], "0123abcd");

	assert_eq!(&Capture[3], "debug");

	assert!(Pattern.captures("plain-name").is_none());

	let _:&Path = Path::new("Target");
}
