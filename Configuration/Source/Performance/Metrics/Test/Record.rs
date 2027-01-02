//! # Performance::Metrics::Test::Record: one stage record fixture for metrics sample tests

/// Build one stage record for a metrics sample test.
pub(crate) fn Fn(
	Stage: &str,

	Owner: &str,

	Cache: Hosted::Stage::Cache_Status,

	Why: Hosted::Stage::Why_Rebuilt,

	Wall: u64,
) -> Hosted::Stage::Record {
	Hosted::Stage::Record {
		Stage: Stage.to_string(),

		Owner: Owner.to_string(),

		Timestamp_Millis: 0,

		Wall_Millis: Wall,

		CPU_Millis: Some(Wall),

		Peak_Memory_Bytes: Some(1024),

		Input_Digest: None,

		Output_Digest: None,

		Cache,

		Why_Rebuilt: Why,

		Changed: false,

		Success: true,
	}
}
