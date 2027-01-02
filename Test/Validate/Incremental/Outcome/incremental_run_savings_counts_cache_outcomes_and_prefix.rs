//! # Test::Validate::Incremental::Outcome::incremental_run_savings_counts_cache_outcomes_and_prefix: Incremental run savings counts cache outcomes and prefix.

/// Incremental run savings counts cache outcomes and prefix.
#[test]
fn incremental_run_savings_counts_cache_outcomes_and_prefix() {

	let Record = |Stage:&str,

	              Cache:Hosted::Stage::Cache_Status,

	              Why:Hosted::Stage::Why_Rebuilt,

	              Wall:u64,

	              Success:bool| {
		Hosted::Stage::Record {
			Stage:Stage.to_string(),

			Owner:String::from("Test"),

			Timestamp_Millis:0,

			Wall_Millis:Wall,

			CPU_Millis:None,

			Peak_Memory_Bytes:None,

			Input_Digest:None,

			Output_Digest:None,

			Cache,

			Why_Rebuilt:Why,

			Changed:false,

			Success,
		}
	};

	let Records = vec![
		Record(
			"Maintain.Gate.CheckA",

			Hosted::Stage::Cache_Status::Hit,

			Hosted::Stage::Why_Rebuilt::Current,

			5,

			true,
		),

		Record(
			"Maintain.Gate.CheckB",

			Hosted::Stage::Cache_Status::Miss,

			Hosted::Stage::Why_Rebuilt::Cold,

			20,

			true,
		),

		Record(
			"Maintain.Gate.CheckC",

			Hosted::Stage::Cache_Status::Uncached,

			Hosted::Stage::Why_Rebuilt::Always_Run,

			7,

			false,
		),

		Record(
			"Maintain.Validate.Other",

			Hosted::Stage::Cache_Status::Hit,

			Hosted::Stage::Why_Rebuilt::Current,

			100,

			true,
		),
	];

	let Savings = Incremental::Run_Savings(&Records, "Maintain.Gate");

	assert_eq!(Savings["runs"], 3);

	assert_eq!(Savings["hits"], 1);

	assert_eq!(Savings["misses"], 1);

	assert_eq!(Savings["uncached"], 1);

	assert_eq!(Savings["failed"], 1);

	assert_eq!(Savings["hit_wall_millis"], 5);

	assert_eq!(Savings["rebuild_wall_millis"], 27);
}

use LibraryMaintain::Validate::Incremental;
