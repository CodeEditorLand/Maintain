//! # Test::Reverse::Support::Check: Assert the derived row invariants.

/// Assert the derived row invariants: non-empty, populated, unique `(Key, Kind)`
/// rows in `Key` then `Kind` order with a derived marshalling `Mode`.
pub(crate) fn Fn(Rows:&[Reverse::Project::Route::Struct::ProjectRoute]) {

	assert!(!Rows.is_empty(), "derived rows");

	let mut Pairs:BBTreeSet<(&str, &str)> = BBTreeSet::new();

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

		assert!(
			[
				"Arguments",

				"Single",

				"Codec",

				"Dynamic",

				"Unresolved"
			]
			.contains(&Each.Mode.as_str()),

			"{} mode `{}`",

			Each.Key,

			Each.Mode
		);

		assert!(
			Pairs.insert((Each.Key.as_str(), Each.Kind.as_str())),

			"duplicate row {} {}",

			Each.Key,

			Each.Kind
		);

		let Family = Each.Source.split(':').next().unwrap_or("");

		assert!(
			["Mountain", "Policy", "HandTable"].contains(&Family),

			"{} source family `{Family}`",

			Each.Key
		);
	}

	let mut Sorted = Rows.to_vec();

	Sorted.sort_by(|Left, Right| {
		Left.Key.cmp(&Right.Key).then(Left.Kind.cmp(&Right.Kind))
	});

	assert_eq!(Rows, &Sorted[..], "rows are not sorted by Key then Kind");
}

use bbtree::unsync::BBTreeSet;

use DeriveReverse::Reverse;
