//! # Test::Knowledge::SampledExtractorContract::Support::Literal_After: The first quoted string literal after `Callee(` - a simple lexical reader,

/// The first quoted string literal after `Callee(` - a simple lexical reader,
/// independent of the extractor.
pub(crate) fn Fn(Text:&str, Callee:&str) -> Vec<String> {

	let Bytes = Text.as_bytes();

	let Needle = Callee.as_bytes();

	let mut Out:Vec<String> = Vec::new();

	let mut Index = 0usize;

	while Index + Needle.len() <= Bytes.len() {
		if &Bytes[Index..Index + Needle.len()] != Needle {
			Index += 1;

			continue;
		}

		let mut After = Index + Needle.len();

		while After < Bytes.len() && (Bytes[After] as char).is_whitespace() {
			After += 1;
		}

		if After >= Bytes.len() || Bytes[After] != b'(' {
			Index += 1;

			continue;
		}

		let mut Depth = 1usize;

		let mut Cursor = After + 1;

		let mut First:Option<String> = None;

		while Cursor < Bytes.len() && Depth > 0 {
			match Bytes[Cursor] {
				b'/' if Cursor + 1 < Bytes.len()

					&& Bytes[Cursor + 1] == b'/' =>
				{
					Cursor += 2;

					while Cursor < Bytes.len() && Bytes[Cursor] != b'\n' {
						Cursor += 1;
					}
				},

				b'/' if Cursor + 1 < Bytes.len()

					&& Bytes[Cursor + 1] == b'*' =>
				{
					Cursor += 2;

					while Cursor + 1 < Bytes.len()

						&& !(Bytes[Cursor] == b'*' && Bytes[Cursor + 1] == b'/')

					{
						Cursor += 1;
					}

					Cursor = (Cursor + 2).min(Bytes.len());
				},

				b'\'' | b'"' | b'`' => {
					let Quote = Bytes[Cursor];

					let mut End = Cursor + 1;

					while End < Bytes.len() {
						if Bytes[End] == b'\\' {
							End += 2;

							continue;
						}

						if Bytes[End] == Quote {
							break;
						}

						End += 1;
					}

					let End = End.min(Bytes.len());

					if First.is_none() {
						First = Some(Text[Cursor + 1..End].to_string());
					}

					Cursor = (End + 1).min(Bytes.len());
				},

				b'(' => {
					Depth += 1;

					Cursor += 1;
				},

				b')' => {
					Depth -= 1;

					Cursor += 1;
				},

				_ => {
					Cursor += 1;
				},
			}
		}

		if let Some(Literal) = First {
			Out.push(Literal);
		}

		Index = Cursor;
	}

	Out
}

use std::path::PathBuf;

use LibraryMaintain::Derive::{
	Command::Extract as CommandExtract,
	Registration::Extract as RegistrationExtract,
};
