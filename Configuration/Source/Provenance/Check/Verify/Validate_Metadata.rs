//! # Provenance::Check::Verify::Validate_Metadata: validate one ledger row's provenance columns, policy, source, certificate and output banners

/// Validate one ledger row's provenance columns, policy, source, canonical
/// certificate freshness and checked-in output banners into `Findings`.
pub(super) fn Fn(
	Root: &Path,

	Row: &Spec::Struct,

	Source: &str,

	Findings: &mut Vec<Finding>,

	Session: &::Generator::Provenance::Digest::Session::Struct<'_>,

	Shard_Roots: &[(String, String)],
) {
	Hosted::Scan::Cache::Bind(Root);

	let Regen = match Row.Regen.is_empty() {
		true => "",

		false => Row.Regen.as_str(),
	};

	for (Field, Value) in [
		("ID", &Row.ID),
		("Producer", &Row.Producer),
		("Version", &Row.Version),
		("Schema", &Row.Schema),
		("Regen", &Row.Regen),
		("Policy", &Row.Policy),
	] {
		if Value.is_empty() {
			Findings.push(Finding::New(
				&Row.ID,
				Kind::MetadataMissing,
				"",
				format!("{Field} is empty"),
				Regen,
			));
		}
	}

	if !Row.Policy.is_empty()
		&& !::Generator::Provenance::Contract::Policy_Allowed(&Row.Policy)
	{
		Findings.push(Finding::New(
			&Row.ID,
			Kind::MetadataInvalid,
			"",
			format!(
				"Policy `{}` is not CheckedIn, BuildOnly, Mixed or \
				 DirectiveOnly",
				Row.Policy
			),
			Regen,
		));
	} else if !Row.Policy.is_empty() {
		let Expected =
			::Generator::Provenance::Contract::Expected_Policy(&Row.Outputs);

		if Expected != Row.Policy {
			Findings.push(Finding::New(
				&Row.ID,
				Kind::MetadataInvalid,
				"",
				format!(
					"Policy `{}` does not match the declared outputs \
					 (expected `{Expected}`)",
					Row.Policy
				),
				Regen,
			));
		}
	}

	let Expected_Coverage =
		::Generator::Provenance::Contract::Expected_Certificate_Policy(
			&Row.Outputs,
			&Row.Certificate,
			&Row.Gate,
		);

	if Expected_Coverage.is_empty() {
		// The MissingCoverage check below owns rows with outputs and neither a
		// certificate nor a gate.
	} else if !::Generator::Provenance::Contract::Certificate_Policy_Allowed(
		&Row.Certificate_Policy,
	) {
		Findings.push(Finding::New(
			&Row.ID,
			Kind::InvalidPolicy,
			"",
			format!(
				"CertificatePolicy `{}` is not Canonical, GateOnly or \
				 DirectiveOnly",
				Row.Certificate_Policy
			),
			Regen,
		));
	} else if Row.Certificate_Policy != Expected_Coverage {
		Findings.push(Finding::New(
			&Row.ID,
			Kind::InvalidPolicy,
			"",
			format!(
				"CertificatePolicy `{}` does not match the declared outputs, \
				 certificate and gate (expected `{Expected_Coverage}`)",
				Row.Certificate_Policy
			),
			Regen,
		));
	}

	if !Source.is_empty() && !Root.join(Source).is_file() {
		Findings.push(Finding::New(
			&Row.ID,
			Kind::MetadataInvalid,
			Source,
			format!("generator source `{Source}` is missing"),
			Regen,
		));
	}

	if Row.Inputs.is_empty() {
		Findings.push(Finding::New(
			&Row.ID,
			Kind::MetadataMissing,
			"",
			String::from("no Inputs declared"),
			Regen,
		));
	}

	// Coverage policy: a row that emits outputs is covered either by a
	// canonical certificate or by the named gate/validator that owns its
	// semantic freshness. A row with outputs and neither is uncovered.
	if !Row.Outputs.is_empty()
		&& Row.Certificate.is_empty()
		&& Row.Gate.is_empty()
	{
		Findings.push(Finding::New(
			&Row.ID,
			Kind::MissingCoverage,
			"",
			String::from(
				"row emits outputs with neither a canonical certificate nor a \
				 named gate",
			),
			Regen,
		));
	}

	if !Row.Certificate.is_empty()
		&& !Row.Outputs.iter().any(|Each| Each == &Row.Certificate)
	{
		Findings.push(Finding::New(
			&Row.ID,
			Kind::CertificateNotDeclared,
			&Row.Certificate,
			format!(
				"certificate `{}` is not one of the row's declared outputs",
				Row.Certificate
			),
			Regen,
		));
	}

	if !Row.Certificate.is_empty() {
		let At = Root.join(&Row.Certificate);

		let Scanned = Hosted::Scan::File::Parsed::<(
			String,
			Result<Hosted::Derivation::Certificate, String>,
		)>("provenance-certificate", &At, |Text| {
			(Text.to_string(), Hosted::Certificate::Parse(Text))
		});

		match Scanned {
			Err(Why) => {
				Findings.push(Finding::New(
					&Row.ID,
					Kind::CertificateMissing,
					&Row.Certificate,
					format!("certificate `{}`: {Why}", Row.Certificate),
					Regen,
				));
			},

			Ok(Scanned) => {
				let (Text, Certificate) = Scanned.as_ref();

				match Certificate {
					Ok(Cert) => {
						if Cert.Schema == Hosted::Certificate::Schema {
							let Stage = "Maintain.Provenance.Certificate";

							let Name = Row.ID.as_str();

							let Identity = Certificate_Check_Identity::Fn(
								Row,
								Cert,
								Text.as_str(),
								Session,
								Shard_Roots,
							);

							let Cached = match &Identity {
								Ok(Identity) => {
									crate::Validate::Incremental::Probe(
										Root, Identity, Stage, Name,
									)
									.Is_Hit()
								},

								Err(_) => false,
							};

							if !Cached {
								let Before = Findings.len();

								if !Cert.Generator.is_empty() {
									if let Some(Problem) =
										Hosted::Certificate::Check_Generator(
											Cert,
											&Row.Producer,
										) {
										Findings.push(Finding::New(
											&Row.ID,
											Kind::CertificateGenerator,
											&Row.Certificate,
											Problem.Detail,
											Regen,
										));
									}
								}

								for Problem in Hosted::Certificate::Verify(Cert)
									.into_iter()
									.chain(
										::Generator::Provenance::Digest::Certificate::Fresh_Certificate_Session::Fn(
											Cert, Root, Session,
										),
									)

								{
									let Problem_Regen =
										match Problem.Regen.is_empty() {
											true => Regen.to_string(),

											false => Problem.Regen,
										};

									let Finding_Kind =
										Kind::From_Problem_Code(&Problem.Code);

									let Detail = match Finding_Kind {
										Kind::DomainFinding => {
											format!(
												"[{}] {}",

												Problem.Code, Problem.Detail
											)
										},

										_ => Problem.Detail,
									};

									Findings.push(Finding {
										ID:Row.ID.clone(),
										Kind:Finding_Kind,
										Path:Problem.Path,
										Detail,
										Regen:Problem_Regen,
									});
								}

								if Findings.len() == Before {
									if let Ok(Identity) = &Identity {
										let _ = crate::Validate::Incremental::Record(
											Root, Identity, Stage, Name,
										);
									}
								}
							}
						} else {
							let Declared = match Cert.Schema.is_empty() {
								true => Cert.Version.clone(),

								false => Cert.Schema.clone(),
							};

							if !Declared.is_empty() && Declared != Row.Schema {
								Findings.push(Finding::New(
									&Row.ID,
									Kind::CertificateSchema,
									&Row.Certificate,
									format!(
										"certificate schema `{Declared}` \
										 differs from row Schema `{}`",
										Row.Schema
									),
									Regen,
								));
							}
						}

					},

					Err(Why) => {
						match serde_json::from_str::<Schema_Probe::Struct>(
							Text.as_str(),
						) {
							Ok(Probe) => {
								let Declared = match Probe.Schema.is_empty() {
									true => Probe.Version,

									false => Probe.Schema,
								};

								if !Declared.is_empty()
									&& Declared != Row.Schema
								{
									Findings.push(Finding::New(
										&Row.ID,
										Kind::CertificateSchema,
										&Row.Certificate,
										format!(
											"certificate schema `{Declared}` \
											 differs from row Schema `{}`",
											Row.Schema
										),
										Regen,
									));
								} else {
									Findings.push(Finding::New(
										&Row.ID,
										Kind::CertificateInvalid,
										&Row.Certificate,
										format!(
											"certificate `{}`: {Why}",
											Row.Certificate
										),
										Regen,
									));
								}
							},

							Err(_) => {
								Findings.push(Finding::New(
									&Row.ID,
									Kind::CertificateInvalid,
									&Row.Certificate,
									format!(
										"certificate `{}`: {Why}",
										Row.Certificate
									),
									Regen,
								));
							},
						}
					},
				}
			},
		}
	}

	// The output banner check is independent of certificate coverage: every
	// declared checked-in code or Markdown output must carry the row producer's
	// banner window, and a gate-only row has no certificate to check it.
	for Path in &Row.Outputs {
		if let Err(Why) =
			crate::Provenance::Header::Fn(Root, Path, &Row.Producer, &Row.Version)
		{
			Findings.push(Finding::New(
				&Row.ID,
				Kind::HeaderMismatch,
				Path,
				Why,
				Regen,
			));
		}
	}
}

use std::path::Path;

use crate::Provenance::Check::{Finding, Kind};

use super::{Certificate_Check_Identity, Schema_Probe, Spec};
