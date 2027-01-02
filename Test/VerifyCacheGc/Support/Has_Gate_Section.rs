//! # Test::VerifyCacheGc::Support::Has_Gate_Section: whether the ledger holds a gate outcome section marker

/// Whether the ledger holds a gate outcome section marker.
pub(crate) fn Fn(Root: &Path) -> bool {
	Hosted::Stage::Cache::Manager_Of(Root).Entries().into_iter().any(|Entry| {
		Entry.Namespace == "maintain-gate"
			&& serde_json::from_value::<Hosted::Stage::Cache::Marker>(
				Entry.Payload,
			)
			.ok()
			.is_some_and(|Marker| {
				Marker
					.Outputs
					.iter()
					.any(|Output| Output.At == "gate:Catalogue#Outcome")
			})
	})
}

use std::path::Path;
