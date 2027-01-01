//! # Test::Documentation::Documentation::Render::RenderScheduleAffected: RenderScheduleAffected

#[test]
fn RenderScheduleAffected() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("render-schedule");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	let Root = At.as_path();

	let Alpha =
		crate::Support::Land::Element(Root, "Alpha", "pub fn alpha() {}\n");

	let Beta =
		crate::Support::Land::Element(Root, "Beta", "pub fn beta() {}\n");

	let Gamma =
		crate::Support::Land::Element(Root, "Gamma", "pub fn gamma() {}\n");

	let Targets = vec![Alpha.clone(), Beta.clone(), Gamma.clone()];

	let Active = "1.0.0-nightly (test)";

	let Calls = Arc::new(AtomicUsize::new(0));

	let Built = Arc::new(Mutex::new(Vec::<String>::new()));

	let Cold = Schedule::Fn(Root, Active, &Targets, {
		let Calls = Arc::clone(&Calls);

		let Built = Arc::clone(&Built);

		move |Root: &Path, Target: &Scope::Struct| -> Type<Outcome::Struct> {
			Built
				.lock()
				.unwrap_or_else(|Each| Each.into_inner())
				.push(Target.Name.clone());

			Calls.fetch_add(1, Ordering::SeqCst);

			crate::Support::Land::Fake(Root, Target, Active, Calls.as_ref())
		}
	})
	.expect("cold schedule");

	assert_eq!(Calls.load(Ordering::SeqCst), 3);

	let Names: Vec<String> =
		Cold.iter().map(|Each| Each.Name.clone()).collect();

	assert_eq!(
		Names,
		vec!["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()]
	);

	assert!(Cold.iter().all(|Each| Each.Cache == Cache_Status::Miss));

	assert!(Cold.iter().all(|Each| Each.Why == Why_Rebuilt::Cold));

	let mut Cold_Built =
		Built.lock().unwrap_or_else(|Each| Each.into_inner()).clone();

	Cold_Built.sort();

	assert_eq!(
		Cold_Built,
		vec!["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()]
	);

	Built.lock().unwrap_or_else(|Each| Each.into_inner()).clear();

	let Warm = Schedule::Fn(Root, Active, &Targets, {
		let Calls = Arc::clone(&Calls);

		let Built = Arc::clone(&Built);

		move |Root: &Path, Target: &Scope::Struct| -> Type<Outcome::Struct> {
			Built
				.lock()
				.unwrap_or_else(|Each| Each.into_inner())
				.push(Target.Name.clone());

			Calls.fetch_add(1, Ordering::SeqCst);

			crate::Support::Land::Fake(Root, Target, Active, Calls.as_ref())
		}
	})
	.expect("warm schedule");

	assert_eq!(Calls.load(Ordering::SeqCst), 3);

	assert!(Built.lock().unwrap_or_else(|Each| Each.into_inner()).is_empty());

	assert!(Warm.iter().all(|Each| Each.Cache == Cache_Status::Hit));

	assert!(Warm.iter().all(|Each| Each.Why == Why_Rebuilt::Current));

	fs::write(
		Alpha.Directory.join("Configuration/Source/Library.rs"),
		"pub fn alpha() -> u32 { 3 }\n",
	)
	.expect("changed alpha source");

	Built.lock().unwrap_or_else(|Each| Each.into_inner()).clear();

	let Changed = Schedule::Fn(Root, Active, &Targets, {
		let Calls = Arc::clone(&Calls);

		let Built = Arc::clone(&Built);

		move |Root: &Path, Target: &Scope::Struct| -> Type<Outcome::Struct> {
			Built
				.lock()
				.unwrap_or_else(|Each| Each.into_inner())
				.push(Target.Name.clone());

			Calls.fetch_add(1, Ordering::SeqCst);

			crate::Support::Land::Fake(Root, Target, Active, Calls.as_ref())
		}
	})
	.expect("changed schedule");

	assert_eq!(Calls.load(Ordering::SeqCst), 4);

	assert_eq!(
		*Built.lock().unwrap_or_else(|Each| Each.into_inner()),
		vec!["Alpha".to_string()],
	);

	assert_eq!(Changed.len(), 3);

	assert_eq!(Changed[0].Name, "Alpha");

	assert_eq!(Changed[0].Cache, Cache_Status::Miss);

	assert_eq!(Changed[0].Why, Why_Rebuilt::Input_Changed);

	assert_eq!(Changed[1].Cache, Cache_Status::Hit);

	assert_eq!(Changed[2].Cache, Cache_Status::Hit);

	let Two_Gib = Resources {
		Parallelism: 16,

		Available_Memory_Bytes: Some(2 * 1024 * 1024 * 1024),
	};

	assert_eq!(Within::Resolve(Two_Gib, None), 1);

	let Eight_Gib = Resources {
		Parallelism: 16,

		Available_Memory_Bytes: Some(8 * 1024 * 1024 * 1024),
	};

	assert_eq!(Within::Resolve(Eight_Gib, None), 4);

	assert_eq!(Within::Resolve(Eight_Gib, Some(2)), 2);

	let Unknown = Resources { Parallelism: 8, Available_Memory_Bytes: None };

	assert_eq!(Within::Resolve(Unknown, None), 8);

	let Tiny =
		Resources { Parallelism: 16, Available_Memory_Bytes: Some(1024) };

	assert_eq!(Within::Resolve(Tiny, None), 1);

	assert!(Within::Fn() >= 1);

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::Path,
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicUsize, Ordering},
	},
};

use ::Generator::Runtime::Error::Result::Type;
use Hosted::{
	Execution::Worker::Resources,
	Stage::{Cache_Status, Why_Rebuilt},
};
use ::DocumentationCore::Scope;
use LibraryMaintain::Documentation::Render::{Outcome, Schedule, Within};
