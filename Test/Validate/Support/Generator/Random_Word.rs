//! # Test::Validate::Support::Generator::Random_Word: Random word of the given length from an alphabet.

/// Random word of the given length from an alphabet.
pub(crate) fn Fn(
	Random: &mut dyn FnMut() -> f64,

	Length: usize,

	Alphabet: &str,
) -> String {
	let Letters: Vec<char> = Alphabet.chars().collect();

	let mut Out = String::new();

	for _ in 0..Length {
		Out.push(Letters[RandomInt(Random, 0, Letters.len() - 1)]);
	}

	Out
}

use crate::Support::Generator::Random_Integer::Fn as RandomInt;
