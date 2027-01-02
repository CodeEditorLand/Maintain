//! # Implementation::Parse::VocabularyRefs: Every `Store::Foundation::Vocabulary::<Path>::Const` reference in a source text.
//!
//! ## Contract
//!
//! - `Fn`: Every `Store::Foundation::Vocabulary::<Path>::Const` reference in a
//!   source text, as the module path below the vocabulary root joined with
//!   `::`.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Parse`; the parent module owns the shared
//!   contract.

/// Every `Store::Foundation::Vocabulary::<Path>::Const` reference in a source
/// text.
pub fn Fn(Text: &str) -> BBTreeSet<String> {
	let mut Out: BBTreeSet<String> = BBTreeSet::new();

	for Part in Text.split("Store::Foundation::Vocabulary::").skip(1) {
		let Bytes = Part.as_bytes();

		let mut Segments: Vec<String> = Vec::new();

		let mut Index = 0usize;

		loop {
			let Start = Index;

			while Index < Bytes.len()
				&& (Bytes[Index].is_ascii_alphanumeric()
					|| Bytes[Index] == b'_')
			{
				Index += 1;
			}

			if Index == Start {
				break;
			}

			Segments.push(Part[Start..Index].to_string());

			if Part[Index..].starts_with("::")
				&& Index + 2 < Bytes.len()
				&& (Bytes[Index + 2].is_ascii_alphanumeric()
					|| Bytes[Index + 2] == b'_')
			{
				Index += 2;
			} else {
				break;
			}
		}

		if Segments.last().map(String::as_str) == Some("Const") {
			Segments.pop();

			if !Segments.is_empty() {
				Out.insert(Segments.join("::"));
			}
		}
	}

	Out
}

use bbtree::unsync::BBTreeSet;
