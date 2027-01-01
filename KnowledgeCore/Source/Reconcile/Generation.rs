//! # Knowledge::Reconcile::Generation: the generation of a Plan, a digest over its own selected records

/// The generation of a Plan: a digest over its own selected records.
///
/// The name says which family this is; the generation says which selection.
pub fn Fn(Name: &str, Operation: &[(String, Vec<u8>)]) -> String {
	let mut Sorted: Vec<(&String, &Vec<u8>)> =
		Operation.iter().map(|(Key, Value)| (Key, Value)).collect();

	Sorted.sort_by(|Left, Right| Left.0.cmp(Right.0));

	let mut Canonical = String::new();

	Canonical.push_str(Name);

	Canonical.push('\n');

	for (Key, Value) in Sorted {
		Canonical.push_str(Key);

		Canonical.push('\n');

		Canonical
			.push_str(&Digest::IdentityDigest::Fn(Value).Text().to_string());

		Canonical.push('\n');
	}

	Digest::IdentityDigest::Fn(Canonical.as_bytes()).Text().to_string()
}

use Identity::Digest;
