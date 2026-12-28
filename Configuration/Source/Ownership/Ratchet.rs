//! # Ownership::Ratchet: shrink-only baseline of accepted legacy ownership findings
//!
//! ## Contract
//!
//! - `Entry`: the stable identity of one accepted finding (`Kind`, `Path`,
//!   `Producer`, `Consumer`); the free-text `Detail` is not part of the key.
//! - `Accepted`: the remaining legacy findings after the 2026-12-28 burndown:
//!   twelve internal JSON artifacts owned by the redb/projection migration
//!   lanes and the two `Maintain.DecisionPolicy` outputs that are declared but
//!   not yet regenerated under the build hold. The ownership gate and
//!   `Build::Order` treat these as legacy warnings, never as silent passes;
//!   every finding outside this list blocks.
//! - `Accepts` / `Accepts_Finding`: typed membership lookup used by
//!   `Ownership::Check` and `Build::Order`.
//! - `MUST` shrink: remove entries as their migration lands (redb rows or typed
//!   projections for JSON, producer rows for unowned mirrors, declared
//!   consumers for reads). Never add an entry to silence a new violation.
//!
//! ## Limits
//!
//! - This is a typed Rust ratchet, not a generated artifact and not a JSON
//!   baseline; it contains only finding identities, never artifact contents.

/// One accepted legacy ownership finding identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {
	/// Ownership finding kind (`ArtifactWithoutProducer`,
	/// `InternalJSONArtifact`, ...).
	pub Kind:&'static str,

	/// Artifact or referenced generated path.
	pub Path:&'static str,

	/// Producer id involved, when known.
	pub Producer:&'static str,

	/// Consumer Element/crate involved, when known.
	pub Consumer:&'static str,
}

/// Accepted legacy findings, sorted by kind, path, producer and consumer.
pub static Accepted:&[Entry] = &[
	Entry {
		Kind:"InternalJSONArtifact",

		Path:"Element/Cocoon/Configuration/Generated/.Water_Emit.json",

		Producer:"Water.Emit.Cocoon",

		Consumer:"",
	},
	Entry {
		Kind:"InternalJSONArtifact",

		Path:"Element/Exchange/Configuration/Generated/Catalog.json",

		Producer:"Exchange.Catalog",

		Consumer:"",
	},
	Entry {
		Kind:"InternalJSONArtifact",

		Path:"Element/Exchange/Configuration/Generated/Generation.json",

		Producer:"Exchange.Generation",

		Consumer:"",
	},
	Entry {
		Kind:"InternalJSONArtifact",

		Path:"Element/Maintain/Model/ImplementationState.json",

		Producer:"Maintain.Derive.Implementation",

		Consumer:"",
	},
	Entry {
		Kind:"InternalJSONArtifact",

		Path:"Element/Mountain/Configuration/Generated/Water/.Water_Emit.json",

		Producer:"Water.Emit.Emit",

		Consumer:"",
	},
	Entry {
		Kind:"InternalJSONArtifact",

		Path:"Element/Mountain/Configuration/Generated/Water/ILanguageFeaturesService.json",

		Producer:"Water.Emit.Emit",

		Consumer:"",
	},
	Entry {
		Kind:"InternalJSONArtifact",

		Path:"Element/Mountain/Configuration/Source/IPC/Generated/DiscardVocabulary.json",

		Producer:"Maintain.Codegen.Sync",

		Consumer:"",
	},
	Entry {
		Kind:"InternalJSONArtifact",

		Path:"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.json",

		Producer:"Maintain.Codegen.Sync",

		Consumer:"",
	},
	Entry {
		Kind:"InternalJSONArtifact",

		Path:"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/Certificates.json",

		Producer:"Mountain.ReactorConformance",

		Consumer:"",
	},
	Entry {
		Kind:"InternalJSONArtifact",

		Path:"Element/Vine/Configuration/Generated/.Water_Emit.json",

		Producer:"Water.Emit.Vine",

		Consumer:"",
	},
	Entry {
		Kind:"InternalJSONArtifact",

		Path:"Element/Water/Generated/Water/ILanguageFeaturesService.json",

		Producer:"Water.Surface",

		Consumer:"",
	},
	Entry {
		Kind:"InternalJSONArtifact",

		Path:"Element/Water/Summary.json",

		Producer:"Water.Emit.Summary",

		Consumer:"",
	},
	Entry {
		Kind:"MissingArtifact",

		Path:"Element/Common/TypeScript/Generated/DecisionPolicy/DecisionPolicy.ts",

		Producer:"Maintain.DecisionPolicy",

		Consumer:"",
	},
	Entry {
		Kind:"MissingArtifact",

		Path:"Element/Mountain/Configuration/Generated/DecisionPolicy/DecisionPolicy.rs",

		Producer:"Maintain.DecisionPolicy",

		Consumer:"",
	},
];

/// Whether the given finding identity is accepted by the legacy ratchet.
pub fn Accepts(Kind:&str, Path:&str, Producer:&str, Consumer:&str) -> bool {
	Accepted.iter().any(|Each| {
		Each.Kind == Kind
			&& Each.Path == Path
			&& Each.Producer == Producer
			&& Each.Consumer == Consumer
	})
}

/// Whether one derived ownership finding is accepted by the legacy ratchet.
pub fn Accepts_Finding(Finding:&super::Model::Finding) -> bool {
	Accepts(&Finding.Kind, &Finding.Path, &Finding.Producer, &Finding.Consumer)
}
