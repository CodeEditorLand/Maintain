//! # Provenance::Contract: paths, schema tags and policy vocabulary
//!
//! ## Contract
//!
//! - Holds the ledger path, manifest path, schema tags and the closed policy
//!   vocabulary shared by the registry, manifest and checks.
//!
//! ## Limits
//!
//! - Constants and pure predicates only.

/// Published generation-ledger rows in the derived store, relative to the Land
/// root. The typed `Registry` tables are the single owner; these rows are the
/// projection cross-Element consumers read.
pub const Ledger_Relative:&str =
	"Target/Knowledge.redb#DerivedGenerationRegistry";

/// Computed provenance manifest rows in the derived store.
pub const Manifest_Relative:&str =
	"Target/Knowledge.redb#DerivedProvenanceLedger";

/// Manifest schema tag.
pub const Manifest_Schema:&str = "Land.Provenance/1";

/// Digest algorithm recorded in the manifest.
pub const Digest_Algorithm:&str = "sha256";

/// Producer recorded in the manifest header.
pub const Generator:&str = "Maintain Provenance";

/// Shared derivation domain id.
pub const Domain_ID:&str = "Maintain.Provenance";

/// Shared derivation domain version.
pub const Domain_Version:&str = "1";

/// Exact command that rebuilds the manifest.
pub const Regen_Command:&str = "cargo run -q -p Maintain -- Provenance";

/// Whether `Policy` is one of the closed row policies.
pub fn Policy_Allowed(Policy:&str) -> bool {
	matches!(Policy, "CheckedIn" | "BuildOnly" | "Mixed" | "DirectiveOnly")
}

/// Generated artifact families that are emitted per build target/variant and
/// never committed, even though their paths live under `.config/land/generated`
/// rather than a `Target` tree. `Store.Freeze.Platform` stamps its canonical
/// certificate `BuildOnly`; the ledger row and digest classification must
/// agree.
const BUILD_ONLY_PREFIXES:&[&str] =
	&[".config/land/generated/platform-freeze/"];

/// Whether an output path lives under a build-only `Target` tree or is a
/// declared per-build artifact under `.config/land/generated`.
pub fn Is_Build_Only(Path:&str) -> bool {
	Path.starts_with("Target/")
		|| Path.contains("/Target/")
		|| BUILD_ONLY_PREFIXES.iter().any(|Prefix| Path.starts_with(*Prefix))
}

/// The policy a row's outputs imply.
pub fn Expected_Policy(Outputs:&[String]) -> &'static str {
	if Outputs.is_empty() {
		return "DirectiveOnly";
	}

	let mut Build = 0usize;

	let mut Checked = 0usize;

	for Output in Outputs {
		let Path = Output.split('#').next().unwrap_or(Output.as_str());

		if Is_Build_Only(Path) {
			Build += 1;
		} else {
			Checked += 1;
		}
	}

	match (Build == 0, Checked == 0) {
		(true, _) => "CheckedIn",

		(_, true) => "BuildOnly",

		_ => "Mixed",
	}
}

/// Whether `CertificatePolicy` is one of the closed coverage-policy values.
pub fn Certificate_Policy_Allowed(Policy:&str) -> bool {
	matches!(Policy, "Canonical" | "GateOnly" | "DirectiveOnly")
}

/// The coverage policy a row's outputs, certificate and gate imply. An empty
/// return means the row emits outputs with neither a certificate nor a gate
/// and is reported as `MissingCoverage`.
pub fn Expected_Certificate_Policy(
	Outputs:&[String],

	Certificate:&str,

	Gate:&str,
) -> &'static str {
	if Outputs.is_empty() {
		return "DirectiveOnly";
	}

	if !Certificate.is_empty() {
		return "Canonical";
	}

	if !Gate.is_empty() {
		return "GateOnly";
	}

	""
}
