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
//! - `From_Headers(Headers) -> Result<Struct, String>`: validates the policy text
//!   carries CORS, frame-ancestor CSP, `! X-Frame-Options`, revalidating
//!   `/*` Cache-Control and immutable rules for every immutable path, then
//!   returns the typed policy.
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
	let Required = [
		"Access-Control-Allow-Origin: *",
		"! X-Frame-Options",
		"Content-Security-Policy: frame-ancestors https://editor.land https://*.editor.land",
		HTML_Cache_Control,
		Immutable_Cache_Control,
	];

	for Each in Required {
		if !Headers.contains(Each) {
			return Err(format!("_headers policy missing: {Each}"));
		}
	}

	for Path in Immutable_Paths {
		if !Headers.contains(Path) {
			return Err(format!("_headers policy missing immutable path: {Path}"));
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
