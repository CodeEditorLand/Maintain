//! # Build::Transaction::Lock::Test: the lock tests

	use super::*;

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

		let Taken = Fn(&Root);

		assert!(
			Taken.is_ok(),
			"a stale lock file must be taken over: {:?}",
			Taken.err().map(|Each| Each.to_string())
		);

		assert_eq!(
			std::fs::read_to_string(Root.join("Target/Build.lock"))
				.unwrap()
				.trim(),
			std::process::id().to_string()
		);

		drop(Taken);

		let _ = std::fs::remove_dir_all(&Root);
	}
