//! # Test::Identity::Derivation::Cases::EveryCaseIsADistinctBuild: Assert every pair of vector cases has a distinct build key.

use crate::Support::Cases::Fn as Cases;

/// Assert every pair of vector cases has a distinct build key.
#[test]
fn Fn() {
	let Cases = Cases();

	for (Index, Each) in Cases.iter().enumerate() {
		for Other in &Cases[Index + 1..] {
			assert_ne!(
				Each.Build, Other.Build,
				"{} and {} are different builds",
				Each.Name, Other.Name
			);
		}
	}
}
