//! # Documentation::Publish::Cache_Policy: the _headers cache-control contract for published rustdoc
//!
//! ## Contract
//!
//! - `HTML_Cache_Control`: `public, max-age=0, must-revalidate` for HTML and
//!   revalidated index/crate pages.
//! - `Immutable_Cache_Control`: `public, max-age=31536000, immutable` for
//!   content-hashed static assets and search-index shards.
//! - `Immutable_Paths`: `/static.files/*` and `/search.index/*`.
//! - `Struct`: typed cache policy carried in every publish manifest (`HTML`,
//!   `Immutable`, `Immutable_Paths`).
//! - `From_Headers(Headers) -> Result<Struct, String>`: validates the
//!   `_headers` blocks: the `/*` block carries CORS, frame-ancestor CSP, `!
//!   X-Frame-Options` and the revalidating HTML `Cache-Control`, and every
//!   immutable path block detaches the root `Cache-Control` (`! Cache-Control`)
//!   and sets the immutable `Cache-Control`; the root must not detach
//!   `Cache-Control`, each block must be unique, carry exactly one matching
//!   `Cache-Control` value, and no unexpected block may set or detach
//!   `Cache-Control` (detach lines are matched case-insensitively); returns the
//!   typed policy.
//!
//! ## Limits
//!
//! - Validates the policy text, not Cloudflare deployment state; one policy for
//!   every per-Element and aggregate tree.

/// Cache-Control for revalidated HTML and index pages.
pub const HTML_Cache_Control: &str = "public, max-age=0, must-revalidate";

/// Cache-Control for content-hashed immutable assets.
pub const Immutable_Cache_Control: &str = "public, max-age=31536000, immutable";

/// Paths served with the immutable cache policy.
pub const Immutable_Paths: &[&str] = &["/static.files/*", "/search.index/*"];

/// Typed cache policy carried in one publish manifest.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Cache-Control for revalidated HTML pages.
	pub HTML: String,

	/// Cache-Control for immutable hashed assets.
	pub Immutable: String,

	/// Paths with the immutable policy.
	pub Immutable_Paths: Vec<String>,
}

/// Validate the `_headers` cache policy and return its typed projection.
pub fn From_Headers(Headers: &str) -> Result<Struct, String> {
	let Normalized = Headers.replace("\r\n", "\n");

	let Root = Select(&Normalized, "/*")?;

	for Each in [
		"Access-Control-Allow-Origin: *",
		"! X-Frame-Options",
		"Content-Security-Policy: frame-ancestors https://editor.land https://*.editor.land",
	] {
		if !Has_Line(Root, Each) {
			return Err(format!("_headers policy missing: {Each}"));
		}
	}

	if Detaches_Cache_Control(Root) {
		return Err(
			"_headers root block must not detach Cache-Control".to_string()
		);
	}

	let Root_Cache = Cache_Control(Root);

	if Root_Cache.len() != 1 || Root_Cache[0] != HTML_Cache_Control {
		return Err(format!(
			"_headers root Cache-Control must be exactly: {HTML_Cache_Control}"
		));
	}

	for Path in Immutable_Paths {
		let Section = Select(&Normalized, Path)?;

		if !Has_Line(Section, "! Cache-Control") {
			return Err(format!(
				"_headers policy missing Cache-Control detach: {Path}"
			));
		}

		let Section_Cache = Cache_Control(Section);

		if Section_Cache.len() != 1
			|| Section_Cache[0] != Immutable_Cache_Control
		{
			return Err(format!(
				"_headers immutable Cache-Control for {Path} must be exactly: {Immutable_Cache_Control}"
			));
		}
	}

	for Each in Normalized.split("\n\n") {
		let Some(Selector) =
			Each.lines().map(str::trim).find(|Line| !Line.is_empty())
		else {
			continue;
		};

		if Selector == "/*" || Immutable_Paths.contains(&Selector) {
			continue;
		}

		if !Cache_Control(Each).is_empty() || Detaches_Cache_Control(Each) {
			return Err(format!(
				"_headers unexpected Cache-Control block: {Selector}"
			));
		}
	}

	Ok(Struct {
		HTML: HTML_Cache_Control.to_string(),

		Immutable: Immutable_Cache_Control.to_string(),

		Immutable_Paths: Immutable_Paths
			.iter()
			.map(|Each| Each.to_string())
			.collect(),
	})
}

fn Select<'A>(Headers: &'A str, Selector: &str) -> Result<&'A str, String> {
	let Matches: Vec<&str> = Headers
		.split("\n\n")
		.filter(|Each| {
			Each.lines().map(str::trim).find(|Line| !Line.is_empty())
				== Some(Selector)
		})
		.collect();

	match Matches.as_slice() {
		[] => Err(format!("_headers policy missing block: {Selector}")),

		[One] => Ok(*One),

		_ => Err(format!("_headers policy duplicate block: {Selector}")),
	}
}

fn Cache_Control(Block: &str) -> Vec<&str> {
	Block
		.lines()
		.filter_map(|Line| {
			let Line = Line.trim();

			let (Name, Value) = Line.split_once(':')?;

			match Name.trim().eq_ignore_ascii_case("Cache-Control") {
				true => Some(Value.trim()),

				false => None,
			}
		})
		.collect()
}

fn Has_Line(Block: &str, Line: &str) -> bool {
	Block.lines().any(|Each| Each.trim() == Line)
}

fn Detaches_Cache_Control(Block: &str) -> bool {
	Block.lines().any(|Line| {
		let Line = Line.trim();

		Line.strip_prefix('!')
			.map(str::trim)
			.is_some_and(|Name| Name.eq_ignore_ascii_case("Cache-Control"))
	})
}
