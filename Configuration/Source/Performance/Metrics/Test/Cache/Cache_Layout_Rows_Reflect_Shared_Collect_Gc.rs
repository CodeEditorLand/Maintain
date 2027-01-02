//! # Performance::Metrics::Test::Cache::Cache_Layout_Rows_Reflect_Shared_Collect_Gc: Cache::Layout::Rows reflects shared collect and GC metadata.

/// Cache::Layout::Rows reflects shared collect and GC metadata.
#[test]
fn Cache_Layout_Rows_Reflect_Shared_Collect_Gc() {
	let Root = std::env::temp_dir().join(format!(
		"land-performance-cache-collect-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch root");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\n")
		.expect("manifest");

	let Stage = Hosted::Cache::Layout::Directory(
		&Root,
		Hosted::Cache::Layout::Kind::Stage,
	);

	let Limits = Hosted::Cache::Limits {
		Max_Entries: 1,

		Max_Age: None,

		Max_Bytes: None,

		Temp_Grace: std::time::Duration::ZERO,
		..Hosted::Cache::Limits::default()
	};

	let Manager = Hosted::Cache::Manager::Manager::New(
		&Stage,
		Hosted::Cache::Policy::CachePolicyRow::Persistent()
			.With_Limits(Limits),
	);

	let First = Hosted::Cache::Key::Key::Of(
		"layout-test",
		"first",
		"producer",
		"source",
	)
	.expect("first");

	let Second = Hosted::Cache::Key::Key::Of(
		"layout-test",
		"second",
		"producer",
		"source",
	)
	.expect("second");

	Manager.Write(&First, &serde_json::json!({ "n":1 })).expect("first");

	std::thread::sleep(std::time::Duration::from_millis(10));

	Manager.Write(&Second, &serde_json::json!({ "n":2 })).expect("second");

	let Content = |_Entries: &[Hosted::Cache::Entry::Entry]| {
		Hosted::Cache::Collect::Content::default()
	};

	let Content_Ref: &dyn Fn(
		&[Hosted::Cache::Entry::Entry],
	) -> Hosted::Cache::Collect::Content = &Content;

	let Report = Hosted::Cache::Collect::Run(
		&Manager,
		Hosted::Cache::Collect::Options {
			Label: "stage-cache",

			Keep: Some(&Second),

			Dead: None,

			Content: Content_Ref,

			Sweep_Objects: true,

			Sweep_Trees: false,
		},
	);

	assert_eq!(Report.Evicted, 1);

	assert_eq!(Report.Snapshot.Entries, 1);

	let Rows = crate::Performance::Metrics::Cache::Layout::Rows(&Root);

	let Stage_Row = Rows
		.iter()
		.find(|Each| Each.Kind == "stage-cache")
		.expect("stage row");

	assert!(Stage_Row.Present);

	assert_eq!(Stage_Row.Entries, 1);

	assert_eq!(Stage_Row.Collects, 1);

	assert_eq!(Stage_Row.Last_Evicted, 1);

	assert_eq!(
		Stage_Row.Limits_Prefix.as_deref(),
		Some("LAND_STAGE_CACHE")
	);

	let Built = Build(&Sample { Cache_Layout: Rows, ..Default::default() });

	assert_eq!(
		Built.Cache_Layout.len(),
		Hosted::Cache::Layout::All().len()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
