//! # Contract::Tests::Facts::Schema::Is_Valid_And_Counted: the authored schema is valid, uniquely named and digest-stable

/// The authored schema is valid, uniquely named and digest-stable.
#[test]
fn Schema_Is_Valid_And_Counted() {
	let Types = Facts::Types();

	assert!(!Types.is_empty(), "contract types are declared");

	assert!(Facts::Validate_Schema(&Types).is_empty());

	let Pins: usize = Types.iter().map(|Each| Each.Pins.len()).sum();

	assert!(Pins > 0, "contract types carry source pins");

	let Names = Types
		.iter()
		.map(|Each| Each.Name.as_str())
		.collect::<bbtree::unsync::BBTreeSet<_>>();

	assert_eq!(Names.len(), Types.len(), "type names are unique");

	let Mutated = Types.clone();

	assert_eq!(Facts::Schema_Digest(&Mutated), Facts::Schema_Digest(&Types));

	assert_eq!(Facts::Schema_Digest(&Types).len(), 64);
}

use crate::Contract::Facts;
