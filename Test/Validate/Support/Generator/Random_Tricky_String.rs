//! # Test::Validate::Support::Generator::Random_Tricky_String: Random string assembled from tricky literal pieces.

/// Random string assembled from tricky literal pieces.
pub(crate) fn Fn(Random: &mut dyn FnMut() -> f64) -> String {
	let Pieces = [
		"plain",
		"with space",
		"hash # inside",
		"bracket [ and ]",
		"quote \" inside",
		"single ' inside",
		"backslash \\ inside",
		"line\nbreak",
		"tab\there",
		"unicode é ☃",
		"",
	];

	let Count = RandomInt(Random, 1, 4);

	let mut Out = String::new();

	for _ in 0..Count {
		Out.push_str(Pieces[RandomInt(Random, 0, Pieces.len() - 1)]);
	}

	Out
}

use crate::Support::Generator::Random_Integer::Fn as RandomInt;
