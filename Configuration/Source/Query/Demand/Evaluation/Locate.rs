//! # Query::Demand::Evaluation::Locate: resolve a TypeScript import specifier to pinned locators
//!
//! ## Contract
//!
//! - `Fn(Locator, From) -> Vec<String>`: returns the candidate repository
//!   locators for one relative import specifier, in lookup order: `<base>.ts`
//!   first and, for an extensionless or `.js`-suffixed specifier,
//!   `<base>/index.ts` second.
//! - `Package(From) -> Vec<String>`: returns the candidate repository locators
//!   for one bare specifier treated as a path below `src/`, in the same lookup
//!   order (`vs/base/common/uri` -> `src/vs/base/common/uri.ts` first).
//! - `Specifier(Locator, From) -> Vec<String>`: dispatches a relative specifier
//!   to `Fn` and any other specifier to `Package`.
//! - `MUST` map the TypeScript ESM `.js`/`.mjs`/`.cjs` suffix back to `.ts`, as
//!   VS Code's sources import `./position.js` while the blob is `position.ts`.
//! - Refuses a package specifier, a specifier that escapes the repository root,
//!   and any candidate outside `src/` or not ending in `.ts`.
//!
//! ## Limits
//!
//! - Does not read the candidate; `Session::Read` decides whether it exists and
//!   whether it is an ordinary blob under the size budget.
//! - A bare specifier is only a candidate path: an external npm package
//!   (`@scope/pkg`, `node:fs`, a URL) produces no candidates, and a package
//!   whose specifier does not name a pinned blob below `src/` is skipped by the
//!   reader rather than guessed from `node_modules`.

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

/// Resolve one TypeScript import specifier to candidate locators: a relative
/// specifier against the importing module, any other specifier as a path below
/// `src/`.
pub(in crate::Query::Demand) fn Specifier(
	Locator:&str,

	From:&str,
) -> Vec<String> {

	match From.starts_with('.') {
		true => Fn(Locator, From),

		false => Package(From),
	}
}

/// Resolve one bare specifier to candidate locators below `src/`.
///
/// Only a plain path-shaped specifier is a candidate: a scoped package, a
/// scheme, an absolute path, a backslash or a `..` segment is refused. The
/// caller reads each candidate at the pinned revision and skips the ones that
/// do not exist, so an external package never resolves by assumption.
pub(in crate::Query::Demand) fn Package(From:&str) -> Vec<String> {

	if From.is_empty()

		|| From.starts_with('/')

		|| From.starts_with('@')

		|| From.contains(':')

		|| From.contains('\\')

	{
		return Vec::new();
	}

	let Segments:Vec<&str> = From.split('/').collect();

	if Segments
		.iter()
		.any(|Each| Each.is_empty() || *Each == "." || *Each == "..")

	{
		return Vec::new();
	}

	let Last = match Segments.last() {
		Some(It) => *It,

		None => return Vec::new(),
	};

	let mut Prefix:Vec<&str> = vec!["src"];

	Prefix.extend(Segments[..Segments.len() - 1].iter().copied());

	let mut Out:Vec<String> = Vec::new();

	match Last.strip_suffix(".ts") {
		Some(Stem) => {
			Out.push(Join(&Prefix, &format!("{Stem}.ts")));
		},

		None => {
			let Stem = Last
				.strip_suffix(".js")
				.or_else(|| Last.strip_suffix(".mjs"))
				.or_else(|| Last.strip_suffix(".cjs"))
				.unwrap_or(Last);

			Out.push(Join(&Prefix, &format!("{Stem}.ts")));

			Out.push(Join(&Prefix, &format!("{Stem}/index.ts")));
		},
	}

	Out.retain(|Each| Each.starts_with("src/") && Each.ends_with(".ts"));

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

	/// A bare `vs/...` specifier maps to the same path below `src/`.
	#[test]
	fn ResolvesBareSpecifierBelowSrc() {
		assert_eq!(
			Package("vs/base/common/uri"),

			vec![
				"src/vs/base/common/uri.ts".to_string(),

				"src/vs/base/common/uri/index.ts".to_string(),
			]
		);

		assert_eq!(
			Package("vs/base/common/uri.js"),

			vec![
				"src/vs/base/common/uri.ts".to_string(),

				"src/vs/base/common/uri/index.ts".to_string(),
			]
		);
	}

	/// External package shapes produce no candidates and are skipped.
	#[test]
	fn RefusesExternalPackageShapes() {
		assert!(Package("@vscode/ripgrep").is_empty());

		assert!(Package("node:fs").is_empty());

		assert!(Package("/absolute/path").is_empty());

		assert!(Package("vs/../../outside").is_empty());

		assert!(Package("vs\\base\\common\\uri").is_empty());
	}

	/// The specifier dispatcher sends relative paths to `Fn` and bare paths to
	/// `Package`.
	#[test]
	fn DispatchesRelativeAndBareSpecifiers() {
		assert_eq!(
			Specifier("src/vs/editor/common/core/range.ts", "./position.js"),

			Fn("src/vs/editor/common/core/range.ts", "./position.js")
		);

		assert_eq!(
			Specifier(
				"src/vs/editor/common/core/range.ts",

				"vs/base/common/uri"
			),

			Package("vs/base/common/uri")
		);
	}
}
