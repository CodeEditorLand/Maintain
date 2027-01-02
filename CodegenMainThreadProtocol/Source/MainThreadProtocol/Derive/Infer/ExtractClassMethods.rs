//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Infer::ExtractClassMethods: extract `$` method names from a stock class body
//!
//! ## Contract
//!
//! - `Fn(Body:&str) -> BBTreeSet<String>`: strip TypeScript member modifiers
//!   and collect every method name starting with `$` that is followed by `(` or
//!   `<`.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Infer`; the parent
//!   module owns the shared contract.

/// Extract the `$` method names of one stock class body.
pub fn Fn(Body: &str) -> BBTreeSet<String> {
	let mut Methods = BBTreeSet::new();

	for RawLine in Body.lines() {
		let mut Line = RawLine.trim_start();

		loop {
			let mut Stripped = false;

			for Modifier in [
				"public",
				"private",
				"protected",
				"static",
				"async",
				"override",
				"readonly",
				"get",
				"set",
			] {
				if let Some(Rest) = Line.strip_prefix(Modifier) {
					if Rest
						.chars()
						.next()
						.map(|Character| Character.is_whitespace())
						.unwrap_or(false)
					{
						Line = Rest.trim_start();

						Stripped = true;

						break;
					}
				}
			}

			if !Stripped {
				break;
			}
		}

		if !Line.starts_with('$') {
			continue;
		}

		let End = Line
			.find(|Character: char| {
				!(Character.is_alphanumeric()
					|| Character == '_'
					|| Character == '$')
			})
			.unwrap_or(Line.len());

		let Name = &Line[..End];

		let Rest = Line[End..].trim_start();

		if Rest.starts_with('(') || Rest.starts_with('<') {
			Methods.insert(Name.to_string());
		}
	}

	Methods
}

use bbtree::unsync::BBTreeSet;
