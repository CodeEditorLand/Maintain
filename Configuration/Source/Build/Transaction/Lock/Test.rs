//! # Build::Transaction::Lock::Test: the lock tests

use std::io::{Read, Seek};

#[test]
fn SecondAcquireIsRefusedUntilTheFirstGuardDrops() {
	let Root = std::env::temp_dir()
		.join(format!("maintain-build-lock-{}", std::process::id()));

	let _ = std::fs::create_dir_all(Root.join("Target"));

	let First = Fn(&Root).expect("first lock");

	let Second = Fn(&Root);

	assert!(Second.is_err(), "second build must be refused");

	let Message = Second.err().unwrap().to_string();

	assert!(
		Message.contains("holds the build lock"),
		"refusal names the lock: {Message}"
	);

	assert!(
		Message.contains(&std::process::id().to_string()),
		"refusal names the owner pid: {Message}"
	);

	drop(First);

	let Third = Fn(&Root);

	assert!(Third.is_ok(), "lock is free after the guard drops");

	drop(Third);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn StaleLockFileFromADeadBuildIsTakenOver() {
	let Root = std::env::temp_dir()
		.join(format!("maintain-build-stale-lock-{}", std::process::id()));

	let _ = std::fs::create_dir_all(Root.join("Target"));

	// A killed build leaves the file behind with its pid, but no live
	// process holds the advisory lock.
	let _ = std::fs::write(Root.join("Target/Build.lock"), "999999\n");

	let mut Taken = Fn(&Root);

	assert!(
		Taken.is_ok(),
		"a stale lock file must be taken over: {:?}",
		Taken.err().map(|Each| Each.to_string())
	);

	{
		let Guard = Taken.as_mut().expect("stale lock guard");

		Guard._File.seek(std::io::SeekFrom::Start(0)).expect("seek lock");

		let mut Owner = String::new();

		Guard._File.read_to_string(&mut Owner).expect("read lock owner");

		assert_eq!(Owner.trim(), std::process::id().to_string());
	}

	drop(Taken);

	assert!(
		!Root.join("Target/Build.lock").exists(),
		"the guard removes the lock file on drop"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SharedLeaseIsRefusedAcrossWorktreesAndReleasedOnDrop() {
	let Base = std::env::temp_dir().join(format!(
		"maintain-build-shared-lease-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Base);

	let Workspace = Base.join("Workspace");

	let First_Root = Workspace.join("Worktree-A");

	let Second_Root = Workspace.join("Worktree-B");

	for Root in [&First_Root, &Second_Root] {
		std::fs::create_dir_all(Root.join("Target")).expect("worktree target");
	}

	std::fs::write(
		Workspace.join("Cargo.toml"),
		"[workspace]\nmembers = []\n",
	)
	.expect("workspace manifest");

	let First = Fn(&First_Root).expect("first worktree lock");

	let Second = Fn(&Second_Root);

	assert!(Second.is_err(), "second worktree build must be refused");

	let Message = Second.err().unwrap().to_string();

	assert!(
		Message.contains("holds the shared build lease"),
		"refusal names the shared lease: {Message}"
	);

	assert!(
		Message.contains(&std::process::id().to_string()),
		"refusal names the owner pid: {Message}"
	);

	drop(First);

	let Third = Fn(&Second_Root).expect("shared lease is free after drop");

	drop(Third);

	let _ = std::fs::remove_dir_all(&Base);
}

use super::*;
