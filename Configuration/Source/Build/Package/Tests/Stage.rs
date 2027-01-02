//! # Build::Package::Tests::Stage: tests of the full package stage and manifest/checksum reuse

pub mod Full_Package_Stage_Cache_Hits_And_Invalidates_On_Input_Change;

pub mod Refuses_Missing_Executable_Node_Resource_And_Unsafe_Destination;

pub mod Reuses_Unchanged_Manifest_Checksums_And_Verify_Report_Across_Stages;

pub mod Skips_Unchanged_Package_Copy_And_Still_Verifies;

pub mod Stages_Rest_Fixture_With_Serve_Entrypoint;

pub mod Stages_Tauri_Fixture_And_Cleans_Stale_App;
