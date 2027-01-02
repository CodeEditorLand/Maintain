//! # DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature::AssignMethods: assign fact methods to the best matching provider variant
//!
//! ## Contract
//!
//! - `Fn(Methods, Variants, Strips, Suffixes) -> BTreeMap<String,
//!   Vec<String>>`: assigns each fact method to the variant with the longest
//!   matching word count and longest label (through `VariantWords::Fn`,
//!   `MethodWords::Fn` and `WordsMatch::Fn`), preserving first-seen method
//!   order and de-duplicating `(variant, method)` pairs.
//! - Words come from `SplitWords`; no method or variant list is authored here.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature`;
//!   the parent module owns the shared contract.

/// Assign each fact method to the variant whose words match best (longest word
/// count, then longest label), so `DocumentRangeSemanticTokens` wins over
/// `SemanticTokens` for the range method and `DocumentRangeFormatting` wins
/// over `DocumentFormatting` for the range formatting method.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Methods: &[String],

	Variants: &[String],

	Strips: &[&str],

	Suffixes: &[&str],
) -> std::collections::BTreeMap<String, Vec<String>> {
	let mut Out: std::collections::BTreeMap<String, Vec<String>> =
		std::collections::BTreeMap::new();

	let mut Seen: std::collections::BTreeSet<(String, String)> =
		std::collections::BTreeSet::new();

	for Method in Methods {
		let Words = MethodWords::Fn(Method, Strips, Suffixes);

		let mut Best: Option<(usize, &String)> = None;

		for Variant in Variants {
			let Variant_Words = VariantWords::Fn(Variant);

			if Variant_Words.is_empty() {
				continue;
			}

			if WordsMatch::Fn(&Variant_Words, &Words) {
				let Score = Variant_Words.len() * 100 + Variant.len();

				if Best.map(|(Each, _)| Score > Each).unwrap_or(true) {
					Best = Some((Score, Variant));
				}
			}
		}

		if let Some((_, Variant)) = Best {
			if Seen.insert((Variant.clone(), Method.clone())) {
				Out.entry(Variant.clone()).or_default().push(Method.clone());
			}
		}
	}

	Out
}

use super::{MethodWords, VariantWords, WordsMatch};
