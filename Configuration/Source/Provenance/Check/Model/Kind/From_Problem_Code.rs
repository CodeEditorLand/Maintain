//! # Provenance::Check::Model::Kind::From_Problem_Code: classify one certificate problem code

impl super::Kind {
	/// Classify one `Hosted::Certificate::Problem.Code`. A code outside the
	/// canonical certificate vocabulary is a `DomainFinding`.
	pub fn From_Problem_Code(Code: &str) -> Self {
		match Code {
			"StaleInput" => Kind::StaleInput,
			"MissingInput" => Kind::MissingInput,
			"UnreadableInput" => Kind::UnreadableInput,
			"DriftedOutput" => Kind::DriftedOutput,
			"MissingOutput" => Kind::MissingOutput,
			"UnreadableOutput" => Kind::UnreadableOutput,
			"Schema" => Kind::Schema,
			"MachineVersion" => Kind::MachineVersion,
			"InvalidPolicy" => Kind::InvalidPolicy,
			"InvalidKey" => Kind::InvalidKey,
			"DependenciesOrder" => Kind::DependenciesOrder,
			"DependencyIdentity" => Kind::DependencyIdentity,
			"KeyMismatch" => Kind::KeyMismatch,
			"EmptyPath" => Kind::EmptyPath,
			"DuplicateRow" => Kind::DuplicateRow,
			"InvalidKind" => Kind::InvalidKind,
			"InvalidDigest" => Kind::InvalidDigest,
			"StageName" => Kind::StageName,
			"StageKey" => Kind::StageKey,
			"StageDigest" => Kind::StageDigest,
			"InvariantID" => Kind::InvariantID,
			"InvariantFailed" => Kind::InvariantFailed,
			"GeneratorAuthority" => Kind::GeneratorAuthority,
			"GeneratorMismatch" => Kind::GeneratorMismatch,
			"DomainMismatch" => Kind::DomainMismatch,
			_ => Kind::DomainFinding,
		}
	}
}

use super::Kind;
