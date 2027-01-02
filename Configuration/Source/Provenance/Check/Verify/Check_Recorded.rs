//! # Provenance::Check::Verify::Check_Recorded: verify one ledger row's recorded manifest fields, certificate identity and current digests

/// Verify one ledger row's recorded manifest fields, certificate identity and
/// current input/output digests into `Findings`.
pub(super) fn Fn(
	Root: &Path,

	Spec: &Spec::Struct,

	Recorded: &BBTreeMap<
		String,
		&::Generator::Provenance::Model::Entry::ModelEntryRow,
	>,

	Certificates: &BBTreeMap<String, Hosted::Derivation::Certificate>,

	Session: &::Generator::Provenance::Digest::Session::Struct<'_>,

	Findings: &mut Vec<Finding>,
) {
	let Regen = match Spec.Regen.is_empty() {
		true => ::Generator::Provenance::Contract::Regen_Command,

		false => Spec.Regen.as_str(),
	};

	let Some(Entry) = Recorded.get(&Spec.ID) else {
		Findings.push(Finding::New(
			&Spec.ID,
			Kind::MissingEntry,
			"",
			String::from("no provenance record; regenerate the manifest"),
			Regen,
		));

		return;
	};

	for (Field, Ledger_Value, Recorded_Value) in [
		("Producer", &Spec.Producer, &Entry.Producer),
		("Version", &Spec.Version, &Entry.Version),
		("Schema", &Spec.Schema, &Entry.Schema),
		("Regen", &Spec.Regen, &Entry.Regen),
		("Policy", &Spec.Policy, &Entry.Policy),
		("Certificate", &Spec.Certificate, &Entry.Certificate),
	] {
		if Ledger_Value != Recorded_Value {
			Findings.push(Finding::New(
				&Spec.ID,
				Kind::MetadataDrift,
				"",
				format!(
					"{Field}: ledger `{Ledger_Value}` differs from \
					 manifest `{Recorded_Value}`"
				),
				Regen,
			));
		}
	}

	// The manifest projects the canonical certificate's Deriver identity;
	// it must still equal the certificate parsed for this row in the metadata
	// pass (one read per row, never a second read here).
	if !Spec.Certificate.is_empty() {
		if let Some(Cert) = Certificates.get(&Spec.ID) {
			for (Field, Certificate_Value, Recorded_Value) in [
				("Machine", &Cert.Machine, &Entry.Machine),
				("Domain", &Cert.Domain, &Entry.Domain),
				("Input", &Cert.Input.0, &Entry.Input),
				("Key", &Cert.Key.0, &Entry.Key),
			] {
				if Certificate_Value != Recorded_Value {
					Findings.push(Finding::New(
						&Spec.ID,
						Kind::MetadataDrift,
						&Spec.Certificate,
						format!(
							"{Field}: certificate `{Certificate_Value}` \
							 differs from manifest `{Recorded_Value}`"
						),
						Regen,
					));
				}
			}
		}
	}

	let Recorded_Inputs: BBTreeMap<
		&str,
		&::Generator::Provenance::Model::Digest_Row::ModelDigest_RowRow,
	> = Entry.Inputs.iter().map(|Each| (Each.Path.as_str(), Each)).collect();

	let Declared_Inputs: BBTreeMap<&str, ()> = Spec
		.Inputs
		.iter()
		.map(|Each| (::Generator::Provenance::Digest::Declared::Clean::Fn(Each), ()))
		.collect();

	// Merkle section verification: the recorded input section and the current
	// input section are folded into per-subtree roots. No changed subtree and
	// the same declared/recorded path set prove every leaf (path, kind, digest,
	// bytes, policy) equal, so only a changed section runs the per-row
	// stale/missing/extra comparison.
	let Current_Input_Rows: Vec<
		::Generator::Provenance::Model::Digest_Row::ModelDigest_RowRow,
	> = Declared_Inputs.keys().map(|Path| Session.Input(*Path)).collect();

	let Unchanged_Inputs = Declared_Inputs.len() == Recorded_Inputs.len()
		&& Declared_Inputs
			.keys()
			.all(|Path| Recorded_Inputs.contains_key(Path))
		&& ::Generator::Provenance::Merkle::Changed_Subtrees(
			&Entry.Inputs,
			&Current_Input_Rows,
		)
		.is_empty();

	if !Unchanged_Inputs {
		for Declared in &Spec.Inputs {
			let Path = ::Generator::Provenance::Digest::Declared::Clean::Fn(Declared);

			if !Recorded_Inputs.contains_key(Path) {
				Findings.push(Finding::New(
					&Spec.ID,
					Kind::ManifestInputMissing,
					Path,
					String::from("declared input has no recorded digest"),
					Regen,
				));

				continue;
			}

			let Some(Recorded) = Recorded_Inputs.get(Path) else {
				continue;
			};

			let Current = Session.Input(Declared);

			if Recorded.Kind == "Symbolic" || Current.Kind == "Symbolic" {
				if Recorded.Kind != Current.Kind {
					Findings.push(Finding::New(
						&Spec.ID,
						Kind::StaleInput,
						Path,
						format!(
							"input `{Path}`: recorded {} now {}",
							Recorded.Kind, Current.Kind
						),
						Regen,
					));
				}

				continue;
			}

			if Recorded.Kind != Current.Kind
				|| Recorded.SHA256 != Current.SHA256
			{
				Findings.push(Finding::New(
					&Spec.ID,
					match Current.Kind == "Missing" {
						true => Kind::MissingInput,

						false => Kind::StaleInput,
					},
					Path,
					format!(
						"input `{Path}`: recorded {} {} now {} {}",
						Recorded.Kind,
						Show::Fn(&Recorded.SHA256),
						Current.Kind,
						Show::Fn(&Current.SHA256)
					),
					Regen,
				));
			}
		}

		for Recorded in &Entry.Inputs {
			if !Declared_Inputs.contains_key(Recorded.Path.as_str()) {
				Findings.push(Finding::New(
					&Spec.ID,
					Kind::ManifestInputExtra,
					&Recorded.Path,
					String::from(
						"manifest records an input the ledger no longer \
						 declares",
					),
					Regen,
				));
			}
		}
	}

	let Recorded_Outputs: BBTreeMap<
		&str,
		&::Generator::Provenance::Model::Digest_Row::ModelDigest_RowRow,
	> = Entry.Outputs.iter().map(|Each| (Each.Path.as_str(), Each)).collect();

	let Declared_Outputs: BBTreeMap<&str, ()> =
		Spec.Outputs.iter().map(|Each| (Each.as_str(), ())).collect();

	for Path in &Spec.Outputs {
		if !Recorded_Outputs.contains_key(Path.as_str()) {
			// The provenance manifest is its own generator's output and
			// cannot record a digest of itself (see `Manifest::Build`);
			// accept the declared output without a recorded digest. Its
			// freshness is owned by the Derivation catalog check.
			if Spec.ID == ::Generator::Provenance::Contract::Domain_ID
				&& Path.as_str()
					== ::Generator::Provenance::Contract::Manifest_Relative
			{
				continue;
			}

			Findings.push(Finding::New(
				&Spec.ID,
				Kind::ManifestOutputMissing,
				Path,
				String::from("declared output has no recorded digest"),
				Regen,
			));

			continue;
		}

		let Some(Recorded) = Recorded_Outputs.get(Path.as_str()) else {
			continue;
		};

		if let Err(Why) =
			Header::Fn(Root, Path, &Spec.Producer, &Spec.Version)
		{
			Findings.push(Finding::New(
				&Spec.ID,
				Kind::HeaderMismatch,
				Path,
				Why,
				Regen,
			));
		}

		let Current = Session.Output(Path);

		if Recorded.Policy == "BuildOnly" && Current.Kind == "Missing" {
			continue;
		}

		if Current.Kind == "Missing" {
			Findings.push(Finding::New(
				&Spec.ID,
				Kind::MissingOutput,
				Path,
				format!(
					"output `{Path}` is missing (recorded {} {})",
					Recorded.Kind,
					Show::Fn(&Recorded.SHA256)
				),
				Regen,
			));

			continue;
		}

		if Recorded.Kind != Current.Kind
			|| Recorded.SHA256 != Current.SHA256
			|| Recorded.Policy != Current.Policy
		{
			Findings.push(Finding::New(
				&Spec.ID,
				Kind::DriftedOutput,
				Path,
				format!(
					"output `{Path}`: recorded {} {} now {} {}",
					Recorded.Kind,
					Show::Fn(&Recorded.SHA256),
					Current.Kind,
					Show::Fn(&Current.SHA256)
				),
				Regen,
			));
		}
	}

	for Recorded in &Entry.Outputs {
		if !Declared_Outputs.contains_key(Recorded.Path.as_str()) {
			Findings.push(Finding::New(
				&Spec.ID,
				Kind::ManifestOutputExtra,
				&Recorded.Path,
				String::from(
					"manifest records an output the ledger no longer \
					 declares",
				),
				Regen,
			));
		}
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use crate::Provenance::Check::{Finding, Kind};
use crate::Provenance::Header;

use super::{Show, Spec};
