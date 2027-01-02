//! # Provenance::Check::Model::Kind::As_Str: the stable wire spelling of one finding kind

impl super::Kind {
	/// The stable wire spelling of this finding kind.
	pub fn As_Str(&self) -> &'static str {
		match self {
			Kind::StaleInput => "StaleInput",
			Kind::MissingInput => "MissingInput",
			Kind::UnreadableInput => "UnreadableInput",
			Kind::DriftedOutput => "DriftedOutput",
			Kind::MissingOutput => "MissingOutput",
			Kind::UnreadableOutput => "UnreadableOutput",
			Kind::HeaderMismatch => "HeaderMismatch",
			Kind::MetadataDrift => "MetadataDrift",
			Kind::MetadataMissing => "MetadataMissing",
			Kind::MetadataInvalid => "MetadataInvalid",
			Kind::CertificateMissing => "CertificateMissing",
			Kind::CertificateInvalid => "CertificateInvalid",
			Kind::CertificateGenerator => "CertificateGenerator",
			Kind::CertificateSchema => "CertificateSchema",
			Kind::CertificateNotDeclared => "CertificateNotDeclared",
			Kind::MissingCoverage => "MissingCoverage",
			Kind::DuplicateID => "DuplicateID",
			Kind::MissingManifest => "MissingManifest",
			Kind::ManifestSchema => "ManifestSchema",
			Kind::ManifestStale => "ManifestStale",
			Kind::DuplicateEntry => "DuplicateEntry",
			Kind::UnknownEntry => "UnknownEntry",
			Kind::MissingEntry => "MissingEntry",
			Kind::ManifestInputMissing => "ManifestInputMissing",
			Kind::ManifestInputExtra => "ManifestInputExtra",
			Kind::ManifestOutputMissing => "ManifestOutputMissing",
			Kind::ManifestOutputExtra => "ManifestOutputExtra",
			Kind::Schema => "Schema",
			Kind::MachineVersion => "MachineVersion",
			Kind::InvalidPolicy => "InvalidPolicy",
			Kind::InvalidKey => "InvalidKey",
			Kind::DependenciesOrder => "DependenciesOrder",
			Kind::DependencyIdentity => "DependencyIdentity",
			Kind::KeyMismatch => "KeyMismatch",
			Kind::EmptyPath => "EmptyPath",
			Kind::DuplicateRow => "DuplicateRow",
			Kind::InvalidKind => "InvalidKind",
			Kind::InvalidDigest => "InvalidDigest",
			Kind::StageName => "StageName",
			Kind::StageKey => "StageKey",
			Kind::StageDigest => "StageDigest",
			Kind::InvariantID => "InvariantID",
			Kind::InvariantFailed => "InvariantFailed",
			Kind::GeneratorAuthority => "GeneratorAuthority",
			Kind::GeneratorMismatch => "GeneratorMismatch",
			Kind::DomainMismatch => "DomainMismatch",
			Kind::DomainFinding => "DomainFinding",
			Kind::ShardMismatch => "ShardMismatch",
		}
	}
}

use super::Kind;
