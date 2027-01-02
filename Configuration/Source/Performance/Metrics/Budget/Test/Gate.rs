//! # Performance::Metrics::Budget::Test::Gate: one `Maintain.Gate` stage record fixture for budget tests

/// Build one `Maintain.Gate` stage record for a budget test.
pub(crate) fn Fn(
	Wall: u64,

	Cache: Hosted::Stage::Cache_Status,
) -> Hosted::Stage::Record {
	Hosted::Stage::Record {
		Stage: String::from("Maintain.Gate"),

		Owner: String::from(
			"Element/Maintain/Configuration/Source/Gate.rs",
		),

		Timestamp_Millis: 0,

		Wall_Millis: Wall,

		CPU_Millis: None,

		Peak_Memory_Bytes: None,

		Input_Digest: None,

		Output_Digest: None,

		Cache,

		Why_Rebuilt: Hosted::Stage::Why_Rebuilt::Cold,

		Changed: false,

		Success: true,
	}
}
