use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicUsize, Ordering},
	},
	time::{Duration, Instant},
};

use super::*;

/// A unique scratch directory removed on drop.
struct Temp {

	Root:PathBuf,
}

impl Temp {

	/// Create an empty scratch directory for one test.
	fn New(Name:&str) -> Self {
		static NEXT:AtomicUsize = AtomicUsize::new(0);

		let Root = std::env::temp_dir().join(format!(
			"land-run-watcher-test-{}-{}-{Name}",

			std::process::id(),

			NEXT.fetch_add(1, Ordering::Relaxed)
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch root");

		Self { Root }
	}
}

impl Drop for Temp {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// A snapshot difference names added, modified and removed files.
#[test]
fn DetectsAddedModifiedAndRemovedFiles() {

	let Scratch = Temp::New("diff");

	let Watched = Scratch.Root.display().to_string();

	std::fs::write(Scratch.Root.join("a.txt"), "one").expect("write a");

	let First = Snapshot::Fn(&[Watched.clone()]);

	assert!(Changed::Fn(&First, &First).is_empty(), "no change at rest");

	std::fs::write(Scratch.Root.join("a.txt"), "a longer body")
		.expect("write a");

	std::fs::write(Scratch.Root.join("b.txt"), "new").expect("write b");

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

	std::fs::remove_file(Scratch.Root.join("b.txt")).expect("remove b");

	let Third = Snapshot::Fn(&[Watched]);

	let Changes = Changed::Fn(&Second, &Third);

	assert!(
		Changes.iter().any(|Each| Each.ends_with("b.txt")),

		"a removed file is reported: {Changes:?}"
	);
}

/// Build output and dependency directories are not observed.
#[test]
fn SkipsBuildAndDependencyDirectories() {

	let Scratch = Temp::New("skip");

	for Relative in
		["Target/out.txt", "node_modules/pkg/index.js", "src/kept.ts"]
	{
		let Path = Scratch.Root.join(Relative);

		std::fs::create_dir_all(Path.parent().expect("parent")).expect("mkdir");

		std::fs::write(&Path, "body").expect("write");
	}

	let Map = Snapshot::Fn(&[Scratch.Root.display().to_string()]);

	let Keys:Vec<&String> = Map.keys().collect();

	assert_eq!(Keys.len(), 1, "only the source file is observed: {Keys:?}");

	assert!(Keys[0].ends_with("kept.ts"));
}

/// Only the configuration inputs that exist under the root are candidates.
#[test]
fn CandidatesListsExistingConfigurationInputs() {

	let Scratch = Temp::New("candidates");

	assert!(
		Candidates(&Scratch.Root).is_empty(),

		"nothing exists in a fresh scratch root"
	);

	std::fs::create_dir_all(Scratch.Root.join(".vscode")).expect("mkdir");

	std::fs::write(Scratch.Root.join(".vscode/land-config.json"), "{}")
		.expect("write config");

	std::fs::create_dir_all(Scratch.Root.join(".config/land")).expect("mkdir");

	std::fs::write(Scratch.Root.join(".config/land/profiles.toml"), "")
		.expect("write profiles");

	let Listed = Candidates(&Scratch.Root);

	assert_eq!(Listed.len(), 2, "both existing inputs are watched: {Listed:?}");

	assert!(Listed.iter().any(|Each| Each.ends_with("land-config.json")));

	assert!(Listed.iter().any(|Each| Each.ends_with("land")));
}

/// A single watched file is observed like a directory.
#[test]
fn ObservesASingleWatchedFile() {

	let Scratch = Temp::New("file");

	let File = Scratch.Root.join("config.json");

	std::fs::write(&File, "{}").expect("write");

	let Map = Snapshot::Fn(&[File.display().to_string()]);

	assert_eq!(Map.len(), 1);

	assert!(Map.contains_key(&File.display().to_string()));
}

/// The running watcher invokes its callback on a change and stops cleanly.
#[test]
fn RunningWatcherInvokesCallbackAndStops() {

	let Scratch = Temp::New("loop");

	let File = Scratch.Root.join("watched.txt");

	std::fs::write(&File, "one").expect("write");

	let Calls = Arc::new(AtomicUsize::new(0));

	let Seen = Arc::clone(&Calls);

	let mut Handle = Start(
		&[Scratch.Root.display().to_string()],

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
}

/// Attaching publishes a change generation and refreshes the reload signal.
#[test]
fn AttachPublishesChangeGeneration() {

	let Scratch = Temp::New("generation");

	std::fs::create_dir_all(Scratch.Root.join(".config/land")).expect("mkdir");

	let Profile = Scratch.Root.join(".config/land/profiles.toml");

	std::fs::write(&Profile, "a").expect("write");

	let Attachment = Attach(&Scratch.Root).expect("watcher attaches");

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
		Scratch.Root.join("Target/Run/reload.signal").exists(),

		"the reload signal is refreshed"
	);
}
