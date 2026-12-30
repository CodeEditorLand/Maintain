//! # Documentation::Publish::Cache_Policy: the _headers cache-control contract for published rustdoc
//!
//! ## Contract
//!
//! - `HTML_Cache_Control`: `public, max-age=0, must-revalidate` for HTML and
//!   revalidated index/crate pages.
//! - `Immutable_Cache_Control`: `public, max-age=31536000, immutable` for
//!   content-hashed static assets and search-index shards.
//! - `Immutable_Paths`: `/static.files/*` and `/search.index/*`.
//! - `Struct`: typed cache policy carried in every publish manifest
//!   (`HTML`, `Immutable`, `Immutable_Paths`).
//! - `From_Headers(Headers) -> Result<Struct, String>`: validates the `_headers`
//!   blocks: the `/*` block carries CORS, frame-ancestor CSP, `! X-Frame-Options`
//!   and the revalidating HTML `Cache-Control`, and every immutable path block
//!   detaches the root `Cache-Control` (`! Cache-Control`) and sets the
//!   immutable `Cache-Control`; returns the typed policy.
//!
//! ## Limits
//!
//! - Validates the policy text, not Cloudflare deployment state; one policy for
//!   every per-Element and aggregate tree.

/// Cache-Control for revalidated HTML and index pages.
pub const HTML_Cache_Control:&str = "public, max-age=0, must-revalidate";

/// Cache-Control for content-hashed immutable assets.
pub const Immutable_Cache_Control:&str =
	"public, max-age=31536000, immutable";

/// Paths served with the immutable cache policy.
pub const Immutable_Paths:&[&str] = &["/static.files/*", "/search.index/*"];

/// Typed cache policy carried in one publish manifest.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Cache-Control for revalidated HTML pages.
	pub HTML:String,

	/// Cache-Control for immutable hashed assets.
	pub Immutable:String,

	/// Paths with the immutable policy.
	pub Immutable_Paths:Vec<String>,
}

/// Validate the `_headers` cache policy and return its typed projection.
pub fn From_Headers(Headers:&str) -> Result<Struct, String> {
	let Normalized = Headers.replace("\r\n", "\n");

	let Root = Block(&Normalized, "/*")
		.ok_or_else(|| "_headers policy missing /* block".to_string())?;

	for Each in [
		"Access-Control-Allow-Origin: *",
		"! X-Frame-Options",
		"Content-Security-Policy: frame-ancestors https://editor.land https://*.editor.land",
	] {
		if !Has_Line(Root, Each) {
			return Err(format!("_headers policy missing: {Each}"));
		}
	}

	let HTML_Line = format!("Cache-Control: {HTML_Cache_Control}");

	if !Has_Line(Root, &HTML_Line) {
		return Err(format!("_headers policy missing: {HTML_Line}"));
	}

	let Immutable_Line = format!("Cache-Control: {Immutable_Cache_Control}");

	if Has_Line(Root, &Immutable_Line) {
		return Err("_headers root block must not use immutable cache policy".to_string());
	}

	for Path in Immutable_Paths {
		let Section = Block(&Normalized, Path)
			.ok_or_else(|| format!("_headers policy missing block: {Path}"))?;

		if !Has_Line(Section, "! Cache-Control") {
			return Err(format!(
				"_headers policy missing Cache-Control detach: {Path}"
			));
		}

		if !Has_Line(Section, &Immutable_Line) {
			return Err(format!(
				"_headers policy missing immutable cache rule: {Path}"
			));
		}
	}

	Ok(Struct {
		HTML:HTML_Cache_Control.to_string(),

		Immutable:Immutable_Cache_Control.to_string(),

		Immutable_Paths:Immutable_Paths
			.iter()
			.map(|Each| Each.to_string())
			.collect(),
	})
}

fn Block<'A>(Headers:&'A str, Selector:&str) -> Option<&'A str> {
	Headers.split("\n\n").find(|Each| {
		Each.lines().map(str::trim).find(|Line| !Line.is_empty()) == Some(Selector)
	})
}

fn Has_Line(Block:&str, Line:&str) -> bool {
	Block.lines().any(|Each| Each.trim() == Line)
}