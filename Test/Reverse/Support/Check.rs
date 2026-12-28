//! # Test::Reverse::Support::Check: Assert the pinned counts and row invariants.

/// Assert the pinned counts and row invariants.
pub(crate) fn Fn(Rows:&[Reverse::Project::Route::Struct::Struct]) {

	let Keys:BTreeSet<&str> =
		Rows.iter().map(|Each| Each.Key.as_str()).collect();

	assert_eq!(Rows.len(), 688, "derived rows");

	assert_eq!(
		Rows.iter().filter(|Each| Each.Kind == "Notification").count(),

		347,

		"derived notification rows"
	);

	assert_eq!(
		Rows.iter().filter(|Each| Each.Kind == "Request").count(),

		341,

		"derived request rows"
	);

	assert_eq!(Keys.len(), 684, "derived distinct keys");

	for Each in Rows {
		assert!(!Each.Key.is_empty(), "empty key");

		assert!(!Each.Shape.is_empty(), "{} empty shape", Each.Key);

		assert!(!Each.Proxy.is_empty(), "{} empty proxy", Each.Key);

		assert!(!Each.Family.is_empty(), "{} empty family", Each.Key);

		assert_eq!(
			Each.HandlerID,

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

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use LibraryMaintain::{
	Codegen::Generator::Reverse as ReverseCodegen,
	Derive::Reverse,
};
