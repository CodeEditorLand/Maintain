//! # Performance::Metrics::Render::Line: one JSONL row with its kind discriminator
//!
//! ## Contract
//!
//! - `Fn(Kind, Value) -> Option<String>`: one JSONL row with its `kind`
//!   discriminator inserted; shared by every metrics JSONL projection
//!   (including `Build::Pipeline::Report::Struct::To_JSONL`).
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// One JSONL row with its `kind` discriminator inserted; shared by every
/// metrics JSONL projection (including `Build::Pipeline::Report::Struct::To_JSONL`).
pub fn Fn(Kind: &str, Value: serde_json::Value) -> Option<String> {
	let serde_json::Value::Object(mut Object) = Value else {
		return None;
	};

	Object.insert(
		String::from("kind"),
		serde_json::Value::String(Kind.to_string()),
	);

	serde_json::to_string(&serde_json::Value::Object(Object)).ok()
}
