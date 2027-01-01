//! # Serve::MapPath: map one request pathname to candidate files under the Rest tree
//!
//! ## Contract
//!
//! - `Fn(Pathname) -> Vec<Candidate>`: maps one request pathname to candidate
//!   files in order. `/` maps to `Host/index.html`; `/Static/Application/vs/*`
//!   and the bare `/vs/*` alias map to `Tree/out/vs/*`; the
//!   `/Static/Application/{extensions,node_modules,node_modules.asar,
//!   resources}/*` trees and the root manifests map to `Tree/*`; every other
//!   `/Static/*` path and the `Worker`, `RestBundle`, `_astro`, `Bundled`,
//!   `Favicon`, `Isolation` and `Telemetry` assets map to `Host/*`, except
//!   `/Static/node_modules*`, `/Static/extensions/*` and
//!   `/Static/extensions.manifest.json`, which map to `Tree/*`; other paths try
//!   `Host/*` then `Tree/*`.
//! - Refuses the internal paths `/serve.js`, `/Host`, `/Host/*`, `/out`,
//!   `/out/*`, `/rewrite`, `/rewrite/*`, and the staged launcher directory
//!   `/Serve`, `/Serve/*` (mechanism: empty `Vec`).
//! - Decodes percent escapes with `decodeURIComponent` semantics; a malformed
//!   escape or invalid UTF-8 returns no candidates.
//!
//! ## Limits
//!
//! - Pure mapping: it does not check that a candidate exists or stays inside
//!   its base; `Serve::Resolve::Fn` owns both checks.
//! - The deny list is lexical on the decoded path; it is not a general
//!   access-control policy.

/// Which staged tree a candidate resolves under.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Base {

	/// The staged `Host/` directory.
	Host,

	/// The Rest tree root.
	Tree,
}

/// One candidate file relative to its base.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Candidate {

	pub Base: Base,

	pub Relative: String,
}

/// Map one request pathname to candidate files under `Host/` or the Rest tree.
pub fn Fn(Pathname: &str) -> Vec<Candidate> {

	let Clean = match Decode(Pathname) {
		Some(Clean) => Clean,

		None => return Vec::new(),
	};

	let Clean = Clean.replace('\\', "/");

	let Clean = match Clean.starts_with('/') {
		true => Clean,

		false => format!("/{Clean}"),
	};

	// The host script and the internal `Host/` staging directory are never
	// request paths: `/serve.js` would expose the host source, and `/Host/...`
	// would bypass the `/RestBundle`/`/_astro`/`/Static/Bundled` aliases. The
	// staged launcher binary lives under `/Serve/` and is refused the same
	// way.
	if Clean == "/serve.js"
		|| Clean == "/Host"
		|| Clean.starts_with("/Host/")

		|| Clean == "/out"
		|| Clean.starts_with("/out/")

		|| Clean == "/rewrite"
		|| Clean.starts_with("/rewrite/")

		|| Clean == "/Serve"
		|| Clean.starts_with("/Serve/")

	{
		return Vec::new();
	}

	if Clean == "/" || Clean == "/index.html" {
		return vec![Make_Candidate(Base::Host, "index.html")];
	}

	// Bare `/vs/...` is the non-bundled Sky Browser layout's entry path and the
	// path some upstream modules request at the origin root. Serve it from the
	// compiled Rest tree exactly like `/Static/Application/vs/...`.
	if Clean.starts_with("/vs/") {
		return vec![Make_Candidate(Base::Tree, &format!("out{Clean}"))];
	}

	if let Some(Rest) = Clean.strip_prefix("/Static/Application/") {
		if Rest.starts_with("vs/") {
			return vec![Make_Candidate(Base::Tree, &format!("out/{Rest}"))];
		}

		if Rest.starts_with("extensions/")

			|| Rest.starts_with("node_modules/")

			|| Rest.starts_with("node_modules.asar/")

			|| Rest.starts_with("resources/")

			|| Rest == "product.json"
			|| Rest == "package.json"
			|| Rest == "extensions.manifest.json"
		{
			return vec![Make_Candidate(Base::Tree, Rest)];
		}

		return vec![Make_Candidate(Base::Tree, &format!("out/{Rest}"))];
	}

	if let Some(Rest) = Clean.strip_prefix("/Static/node_modules/") {
		return vec![Make_Candidate(Base::Tree, Rest)];
	}

	if let Some(Rest) = Clean.strip_prefix("/Static/node_modules.asar/") {
		return vec![Make_Candidate(Base::Tree, Rest)];
	}

	if let Some(Rest) = Clean.strip_prefix("/Static/extensions/") {
		return vec![Make_Candidate(Base::Tree, Rest)];
	}

	if Clean == "/Static/extensions.manifest.json" {
		return vec![Make_Candidate(Base::Tree, "extensions.manifest.json")];
	}

	if Clean.starts_with("/Static/") {
		return vec![Make_Candidate(
			Base::Host,

			Clean.strip_prefix('/').unwrap_or(&Clean),
		)];
	}

	if Clean.starts_with("/RestBundle/")

		|| Clean.starts_with("/_astro/")

		|| Clean.starts_with("/Bundled/")

		|| Clean.starts_with("/Favicon/")

		|| Clean.starts_with("/Isolation/")

		|| Clean.starts_with("/Worker/")

		|| Clean.starts_with("/Telemetry/")

		|| Clean == "/Worker.js"
		|| Clean == "/Manifest.json"
	{
		return vec![Make_Candidate(
			Base::Host,

			Clean.strip_prefix('/').unwrap_or(&Clean),
		)];
	}

	if Clean == "/product.json" {
		return vec![
			Make_Candidate(Base::Host, "product.json"),

			Make_Candidate(Base::Tree, "product.json"),
		];
	}

	let Relative = Clean.strip_prefix('/').unwrap_or(&Clean);

	vec![
		Make_Candidate(Base::Host, Relative),

		Make_Candidate(Base::Tree, Relative),
	]
}

fn Make_Candidate(Staged: Base, Relative: &str) -> Candidate {

	Candidate { Base: Staged, Relative: Relative.to_string() }
}

/// Decode one percent-encoded pathname with `decodeURIComponent` semantics.
fn Decode(Text: &str) -> Option<String> {

	let Bytes = Text.as_bytes();

	let mut Out: Vec<u8> = Vec::with_capacity(Bytes.len());

	let mut Index = 0;

	while Index < Bytes.len() {
		if Bytes[Index] == b'%' {
			if Index + 2 >= Bytes.len() {
				return None;
			}

			Out.push(
				(Parse_Hex(Bytes[Index + 1])? << 4)
					| Parse_Hex(Bytes[Index + 2])?,
			);

			Index += 3;
		} else {
			Out.push(Bytes[Index]);

			Index += 1;
		}
	}

	String::from_utf8(Out).ok()
}

fn Parse_Hex(Byte: u8) -> Option<u8> {

	match Byte {
		b'0'..=b'9' => Some(Byte - b'0'),

		b'a'..=b'f' => Some(Byte - b'a' + 10),

		b'A'..=b'F' => Some(Byte - b'A' + 10),

		_ => None,
	}
}

/// Validates one Candidate row: Relative is required.
pub fn Validate_Candidate(Body: &Candidate) -> Result<(), String> {

	if Body.Relative.trim().is_empty() {
		return Err(String::from("ServeCandidate: Relative is required"));
	}

	Ok(())
}

// Canonical ServeCandidate Container kind (`Body = Candidate`).
Carrier::Define_Container_Kind!(
	CandidateKind,

	"ServeCandidate",

	Candidate,

	Columns = ["Base", "Relative"],

	Validate = Validate_Candidate
);

/// Canonical Container row for one Candidate.
pub type CandidateContainer = Carrier::Row<CandidateKind>;

impl Candidate {

	/// Wraps this Candidate row as one canonical Container row.
	pub fn As_Container(&self) -> CandidateContainer {
		CandidateContainer::From_Body(
			format!("ServeCandidate:{}", self.Relative),

			self.clone(),
		)
	}
}
