//! # Query::Demand::Evaluation::Locate: resolve a relative TypeScript import specifier to pinned locators
//!
//! ## Contract
//!
//! - `Fn(Locator, From) -> Vec<String>`: returns the candidate repository
//!   locators for one relative import specifier, in lookup order: `<base>.ts`
//!   first and, for an extensionless or `.js`-suffixed specifier,
//!   `<base>/index.ts` second.
//! - `MUST` map the TypeScript ESM `.js`/`.mjs`/`.cjs` suffix back to `.ts`, as
//!   VS Code's sources import `./position.js` while the blob is `position.ts`.
//! - Refuses a package specifier, a specifier that escapes the repository root,
//!   and any candidate outside `src/` or not ending in `.ts`.
//!
//! ## Limits
//!
//! - Does not read the candidate; `Session::Read` decides whether it exists and
//!   whether it is an ordinary blob under the size budget.

/// Resolve one relative TypeScript import specifier to candidate locators.
pub(in crate::Query::Demand) fn Fn(Locator:&str, From:&str) -> Vec<String> {
	match From.starts_with('.') {
		true => {},

		false => return Vec::new(),
	}

	let Directory =
		Locator.rsplit_once('/').map(|(Each, _)| Each).unwrap_or("");

	let mut Segments:Vec<&str> =
		Directory.split('/').filter(|Each| !Each.is_empty()).collect();

	for Each in From.split('/') {
		match Each {
			"" | "." => continue,

			".." => {
				match Segments.pop() {
					Some(_) => {},

					None => return Vec::new(),
				}
			},

			Other => Segments.push(Other),
		}
	}

	let Last = match Segments.pop() {
		Some(It) => It,

		None => return Vec::new(),
	};

	let mut Out:Vec<String> = Vec::new();

	match Last.strip_suffix(".ts") {
		Some(Stem) => {
			Out.push(Join(&Segments, &format!("{Stem}.ts")));
		},

		None => {
			let Stem = Last
				.strip_suffix(".js")
				.or_else(|| Last.strip_suffix(".mjs"))
				.or_else(|| Last.strip_suffix(".cjs"))
				.unwrap_or(Last);

			Out.push(Join(&Segments, &format!("{Stem}.ts")));

			Out.push(Join(&Segments, &format!("{Stem}/index.ts")));
		},
	}

	Out.retain(|Each| {
		Each.starts_with("src/")
			&& Each.ends_with(".ts")
			&& !Each.split('/').any(|Segment| {
				Segment.is_empty() || Segment == "." || Segment == ".."
			})
	});

	Out
}

/// Join path segments below `src/` with `/`.
fn Join(Segments:&[&str], Last:&str) -> String {
	let mut Out = Segments.join("/");

	if !Out.is_empty() {
		Out.push('/');
	}

	Out.push_str(Last);

	Out
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// A `.js` specifier maps to the `.ts` blob beside the importing module.
	#[test]
	fn ResolvesDotJsToSiblingTs() {
		assert_eq!(
			Fn("src/vs/editor/common/core/range.ts", "./position.js"),
			vec![
				"src/vs/editor/common/core/position.ts".to_string(),
				"src/vs/editor/common/core/position/index.ts".to_string(),
			]
		);
	}

	/// A parent-relative specifier pops one directory segment.
	#[test]
	fn ResolvesParentRelativeSpecifier() {
		assert_eq!(
			Fn("src/vs/editor/common/core/range.ts", "../model/thing"),
			vec![
				"src/vs/editor/common/model/thing.ts".to_string(),
				"src/vs/editor/common/model/thing/index.ts".to_string(),
			]
		);
	}

	/// Package specifiers and root escapes produce no candidates.
	#[test]
	fn RefusesPackagesAndEscapes() {
		assert!(
			Fn("src/vs/editor/common/core/range.ts", "vs/base/common/uri")
				.is_empty()
		);

		assert!(
			Fn(
				"src/vs/editor/common/core/range.ts",
				"../../../../../outside.js"
			)
			.is_empty()
		);
	}
}
