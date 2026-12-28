//! # Derive::FactKeys::Compute: compute every artifact and the certificate
//!
//! ## Contract
//!
//! - `Fn(RepoRoot) -> Result<Artifacts, String>`: read the protocol fact and
//!   the authored `Route.rs`, derive both tables, render `Keys.rs`, and
//!   serialize the canonical `Land.Certificate/1` freshness certificate
//!   (`Hosted::Derivation::Certificate`): the Deriver's content-addressed
//!   `Input`/`Key` for this domain, input/output digest rows, and
//!   `Metadata.Counts`; two-space JSON with a trailing newline.
//! - Refuses a missing or malformed input fact.
//!
//! ## Limits
//!
//! - Writes nothing; `Write::Fn` owns the file step.

/// The in-memory artifacts and derived counts.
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
	let ProtocolText =
		std::fs::read_to_string(RepoRoot.join(super::Constants::ProtocolFact))
			.map_err(|Why| {
				format!("{}: {Why}", super::Constants::ProtocolFact)
			})?;

	let RouteText = std::fs::read_to_string(
		RepoRoot.join(super::Constants::LanguageRouteSource),
	)
	.map_err(|Why| {
		format!("{}: {Why}", super::Constants::LanguageRouteSource)
	})?;

	let Protocol:serde_json::Value = serde_json::from_str(&ProtocolText)
		.map_err(|Why| format!("{}: {Why}", super::Constants::ProtocolFact))?;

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
	let Key = crate::Derivation::FactKeys::Key_Of(RepoRoot)
		.map_err(|Why| format!("certificate key: {Why}"))?;

	let mut Metadata = std::collections::BTreeMap::new();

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

	let Certificate = Hosted::Derivation::Certificate {
		Schema:super::Constants::Schema.to_string(),

		Machine:Hosted::Derivation::MachineVersion.to_string(),

		Domain:super::Constants::Domain_ID.to_string(),

		Generator:super::Constants::Generator.to_string(),

		Version:super::Constants::Version.to_string(),

		Input:Key.clone(),

		Key,

		Dependencies:Vec::new(),

		Stages:Vec::new(),

		Inputs:vec![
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
		],

		Outputs:vec![
			Hosted::Certificate::DigestRow::From_Bytes(
				super::Constants::KeysRust,
				"File",
				KeysText.as_bytes(),
			)
			.With_Policy(super::Constants::Policy),
		],

		Findings:Vec::new(),

		Invariants:Vec::new(),

		Regen:super::Constants::Regen.to_string(),

		Policy:super::Constants::Policy.to_string(),

		Metadata,
	};

	Hosted::Certificate::JSON(&Certificate)
}
