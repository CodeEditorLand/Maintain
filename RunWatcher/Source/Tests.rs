// # RunWatcher::Tests: snapshot diffs, skipped build directories, watch candidates and stop control

use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicUsize, Ordering},
	},
	time::{Duration, Instant},
};

use super::*;

/// One unique scratch Land root, removed at the end of the test.
fn Scratch_Root(Name: &str) -> PathBuf {
	TestSupport::Scratch::Dir::Fn("land-run-watcher", Name)
}

/// A snapshot difference names added, modified and removed files.
#[test]
fn DetectsAddedModifiedAndRemovedFiles() {
	let Scratch = Scratch_Root("diff");

	let Watched = Scratch.display().to_string();

	std::fs::write(Scratch.join("a.txt"), "one").expect("write a");

	let First = Snapshot::Fn(&[Watched.clone()]);

	assert!(Changed::Fn(&First, &First).is_empty(), "no change at rest");

	std::fs::write(Scratch.join("a.txt"), "a longer body").expect("write a");

	std::fs::write(Scratch.join("b.txt"), "new").expect("write b");

	let Second = Snapshot::Fn(&[Watched.clone()]);

	let Changes = Changed::Fn(&First, &Second);

	assert!(
		Changes.iter().any(|Each| Each.ends_with("a.txt")),
		"a modified file is reported: {Changes:?}"
	);

	assert!(
		Changes.iter().any(|Each| Each.ends_with("b.txt")),
		"an added file is reported: {Changes:?}"
	);

	std::fs::remove_file(Scratch.join("b.txt")).expect("remove b");

	let Third = Snapshot::Fn(&[Watched]);

	let Changes = Changed::Fn(&Second, &Third);

	assert!(
		Changes.iter().any(|Each| Each.ends_with("b.txt")),
		"a removed file is reported: {Changes:?}"
	);

	TestSupport::Scratch::Clean::Fn(&Scratch);
}

/// Build output and dependency directories are not observed.
#[test]
fn SkipsBuildAndDependencyDirectories() {
	let Scratch = Scratch_Root("skip");

	for Relative in
		["Target/out.txt", "node_modules/pkg/index.js", "src/kept.ts"]
	{
		let Path = Scratch.join(Relative);

		std::fs::create_dir_all(Path.parent().expect("parent")).expect("mkdir");

		std::fs::write(&Path, "body").expect("write");
	}

	let Map = Snapshot::Fn(&[Scratch.display().to_string()]);

	let Keys: Vec<&String> = Map.keys().collect();

	assert_eq!(Keys.len(), 1, "only the source file is observed: {Keys:?}");

	assert!(Keys[0].ends_with("kept.ts"));

	TestSupport::Scratch::Clean::Fn(&Scratch);
}

/// Only the configuration inputs that exist under the root are candidates.
#[test]
fn CandidatesListsExistingConfigurationInputs() {
	let Scratch = Scratch_Root("candidates");

	assert!(
		Candidates(&Scratch).is_empty(),
		"nothing exists in a fresh scratch root"
	);

	std::fs::create_dir_all(Scratch.join(".vscode")).expect("mkdir");

	std::fs::write(Scratch.join(".vscode/land-config.json"), "{}")
		.expect("write config");

	std::fs::create_dir_all(Scratch.join(".config/land")).expect("mkdir");

	std::fs::write(Scratch.join(".config/land/profiles.toml"), "")
		.expect("write profiles");

	let Listed = Candidates(&Scratch);

	assert_eq!(Listed.len(), 2, "both existing inputs are watched: {Listed:?}");

	assert!(Listed.iter().any(|Each| Each.ends_with("land-config.json")));

	assert!(Listed.iter().any(|Each| Each.ends_with("land")));

	TestSupport::Scratch::Clean::Fn(&Scratch);
}

/// A single watched file is observed like a directory.
#[test]
fn ObservesASingleWatchedFile() {
	let Scratch = Scratch_Root("file");

	let File = Scratch.join("config.json");

	std::fs::write(&File, "{}").expect("write");

	let Map = Snapshot::Fn(&[File.display().to_string()]);

	assert_eq!(Map.len(), 1);

	assert!(Map.contains_key(&File.display().to_string()));

	TestSupport::Scratch::Clean::Fn(&Scratch);
}

/// The running watcher invokes its callback on a change and stops cleanly.
#[test]
fn RunningWatcherInvokesCallbackAndStops() {
	let Scratch = Scratch_Root("loop");

	let File = Scratch.join("watched.txt");

	std::fs::write(&File, "one").expect("write");

	let Calls = Arc::new(AtomicUsize::new(0));

	let Seen = Arc::clone(&Calls);

	let mut Handle = Start(
		&[Scratch.display().to_string()],
		move || {
			Seen.fetch_add(1, Ordering::SeqCst);
		},
		Duration::from_millis(25),
	)
	.expect("watcher starts");

	// Let the watcher take its baseline snapshot before changing the file.
	std::thread::sleep(Duration::from_millis(100));

	std::fs::write(&File, "a longer changed body").expect("write");

	let Deadline = Instant::now() + Duration::from_secs(5);

	while Calls.load(Ordering::SeqCst) == 0 && Instant::now() < Deadline {
		std::thread::sleep(Duration::from_millis(20));
	}

	Handle.Stop();

	assert!(
		Calls.load(Ordering::SeqCst) >= 1,
		"the watcher invokes its callback when a watched file changes"
	);

	TestSupport::Scratch::Clean::Fn(&Scratch);
}

/// Attaching publishes a change generation and refreshes the reload signal.
#[test]
fn AttachPublishesChangeGeneration() {
	let Scratch = Scratch_Root("generation");

	std::fs::create_dir_all(Scratch.join(".config/land")).expect("mkdir");

	let Profile = Scratch.join(".config/land/profiles.toml");

	std::fs::write(&Profile, "a").expect("write");

	let Attachment = Attach(&Scratch).expect("watcher attaches");

	let Generation = &Attachment.Generation;

	assert_eq!(Generation.load(Ordering::SeqCst), 0);

	// Let the detached watcher take its baseline snapshot.
	std::thread::sleep(Duration::from_millis(100));

	std::fs::write(&Profile, "a longer changed body").expect("write");

	let Deadline = Instant::now() + Duration::from_secs(5);

	while Generation.load(Ordering::SeqCst) == 0 && Instant::now() < Deadline {
		std::thread::sleep(Duration::from_millis(20));
	}

	assert!(
		Generation.load(Ordering::SeqCst) >= 1,
		"a watched change increments the generation"
	);

	assert!(
		Scratch.join("Target/Run/reload.signal").exists(),
		"the reload signal is refreshed"
	);

	TestSupport::Scratch::Clean::Fn(&Scratch);
}
