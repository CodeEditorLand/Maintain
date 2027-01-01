//! # DeriveFactKeys::FactKeys::Compute: compute every artifact and the certificate
//!
//! ## Contract
//!
//! - `Fn(RepoRoot) -> Result<Artifacts, String>`: read the typed protocol rows
//!   from `Target/Knowledge.redb` and the authored `Route.rs`, derive both
//!   tables, render `Keys.rs`, and serialize the canonical `Land.Certificate/1`
//!   freshness certificate (`Hosted::Derivation::Certificate`): the Deriver's
//!   content-addressed `Input`/`Key` for this domain, input/output digest rows,
//!   and `Metadata.Counts`; two-space JSON with a trailing newline.
//! - Refuses a missing or malformed input fact.
//!
//! ## Limits
//!
//! - Writes nothing; `Write::Fn` owns the file step.

/// The in-memory artifacts and derived counts.
#[derive(Clone)]
pub struct Artifacts {

	/// Rendered `Keys.rs` text.
	pub Keys:String,

	/// Rendered `Keys.certificate.json` text.
	pub Certificate:String,

	/// Derived bare SCM methods.
	pub SCM:Vec<String>,

	/// Derived language-feature channels.
	pub Language:Vec<String>,
}

/// Compute every generated artifact and the freshness certificate in memory.
///
/// # Errors
///
/// Returns an error when an input fact is missing, malformed or unparseable.
pub fn Fn(RepoRoot:&std::path::Path) -> Result<Artifacts, String> {

	let Store = RepoRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let ProtocolText = Store::Upstream::VSCodeProtocol::Canonical_Text(&Store)
		.map_err(|Why| format!("{}: {Why}", super::Constants::ProtocolFact))?;

	let Protocol = Store::Upstream::VSCodeProtocol::Read(&Store)
		.map_err(|Why| format!("{}: {Why}", super::Constants::ProtocolFact))?;

	let RouteText = Hosted::Scan::File::Text(
		&RepoRoot.join(super::Constants::LanguageRouteSource),
	)
	.map_err(|Why| {
		format!("{}: {Why}", super::Constants::LanguageRouteSource)
	})?;

	let SCM = super::SCMMethods::Fn(&Protocol)?;

	let Language = super::LanguageFeatureChannels::Fn(&RouteText)?;

	let Keys = super::Render::Fn(&SCM, &Language);

	let Certificate = RenderCertificate(
		RepoRoot,

		&ProtocolText,

		&RouteText,

		&Keys,

		SCM.len(),

		Language.len(),
	)?;

	Ok(Artifacts { Keys, Certificate, SCM, Language })
}

fn RenderCertificate(
	RepoRoot:&std::path::Path,

	ProtocolText:&str,

	RouteText:&str,

	KeysText:&str,

	SCMCount:usize,

	LanguageCount:usize,
) -> Result<String, String> {

	let Key = crate::FactKeys::Domain::Key_Of(RepoRoot)
		.map_err(|Why| format!("certificate key: {Why}"))?;

	let mut Metadata = BBTreeMap::new();

	Metadata.insert(
		String::from("Counts"),

		serde_json::json!({
			"LanguageFeatureChannels": LanguageCount,
			"SCMMethods": SCMCount,
		}),
	);

	Metadata.insert(
		String::from("OutputSchema"),

		serde_json::Value::String(super::Constants::Output_Schema.to_string()),
	);

	let Generator = Hosted::Provenance::Emit::Generator::New(
		super::Constants::Generator,

		super::Constants::Version,

		super::Constants::Domain_ID,

		super::Constants::Regen,
	)
	.With_Policy(super::Constants::Policy);

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Generator, &Key, &[]);

	Certificate.Inputs = vec![
		Hosted::Certificate::DigestRow::From_Bytes(
			super::Constants::ProtocolFact,

			"File",

			ProtocolText.as_bytes(),
		),

		Hosted::Certificate::DigestRow::From_Bytes(
			super::Constants::LanguageRouteSource,

			"File",

			RouteText.as_bytes(),
		),
	];

	Certificate.Outputs = vec![
		Hosted::Certificate::DigestRow::From_Bytes(
			super::Constants::KeysRust,

			"File",

			KeysText.as_bytes(),
		)
		.With_Policy(super::Constants::Policy),
	];

	Certificate.Metadata = Metadata;

	Hosted::Provenance::Emit::JSON(&Certificate)
}


/// Validates one Artifacts row: Keys is required.
pub fn Validate_Artifacts(Body:&Artifacts) -> Result<(), String> {

	if Body.Keys.trim().is_empty() {
		return Err(String::from("DeriveFactKeysArtifacts: Keys is required"));
	}

	Ok(())
}

// Canonical DeriveFactKeysArtifacts Container kind (`Body = Artifacts`).
Carrier::Define_Container_Kind!(
	ArtifactsKind,

	"DeriveFactKeysArtifacts",

	Artifacts,

	Columns = ["Keys", "Certificate", "SCM", "Language"],

	Validate = Validate_Artifacts
);

/// Canonical Container row for one Artifacts.
pub type ArtifactsContainer = Carrier::Row<ArtifactsKind>;

impl Artifacts {

	/// Wraps this Artifacts row as one canonical Container row.
	pub fn As_Container(&self) -> ArtifactsContainer {
		ArtifactsContainer::From_Body(format!("DeriveFactKeysArtifacts:{}", self.Keys), self.clone())
	}
}

use bbtree::unsync::BBTreeMap;
