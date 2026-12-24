//! # Test::Reverse::Support::Check: Assert the pinned counts and row invariants.

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use LibraryMaintain::{Codegen::Generator::Reverse as ReverseCodegen, Derive::Reverse};

/// Assert the pinned counts and row invariants.
pub(crate) fn Fn(Rows:&[Reverse::Project::Route::Struct::Struct]) {
	let Notifications =
		Rows.iter().filter(|Each| Each.Kind == "Notification").count();

	let Requests = Rows.iter().filter(|Each| Each.Kind == "Request").count();

	let Keys:BTreeSet<&str> =
		Rows.iter().map(|Each| Each.Key.as_str()).collect();

	assert_eq!(Rows.len(), 688, "derived rows");

	assert_eq!(Notifications, 347, "derived notification rows");

	assert_eq!(Requests, 341, "derived request rows");

	assert_eq!(Keys.len(), 684, "derived distinct keys");

	for Each in Rows {
		assert!(!Each.Key.is_empty(), "empty key");

		assert!(!Each.Shape.is_empty(), "{} empty shape", Each.Key);

		assert!(!Each.Proxy.is_empty(), "{} empty proxy", Each.Key);

		assert!(!Each.Family.is_empty(), "{} empty family", Each.Key);

		assert_eq!(
			Each.HandlerId,
			format!("Reverse.ts#{}", Each.Key),
			"{} handler id",
			Each.Key
		);

		let Family = Each.Source.split(':').next().unwrap_or("");

		assert!(
			["Mountain", "Policy", "HandTable"].contains(&Family),
			"{} source family `{Family}`",
			Each.Key
		);
	}
}
