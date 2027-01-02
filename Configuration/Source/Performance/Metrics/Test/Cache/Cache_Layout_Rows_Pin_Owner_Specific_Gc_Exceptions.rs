//! # Performance::Metrics::Test::Cache::Cache_Layout_Rows_Pin_Owner_Specific_Gc_Exceptions: Cache::Layout::Rows pins owner-specific GC exceptions.

/// Cache::Layout::Rows pins owner-specific GC exceptions.
#[test]
fn Cache_Layout_Rows_Pin_Owner_Specific_Gc_Exceptions() {
	let Root = std::env::temp_dir().join(format!(
		"land-performance-cache-exceptions-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch root");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\n")
		.expect("manifest");

	for (Kind, Name) in [
		(Hosted::Cache::Layout::Kind::Scan, "scan-entry"),
		(Hosted::Cache::Layout::Kind::Rest_Test_Compile, "rest-test-entry"),
	] {
		let Directory = Hosted::Cache::Layout::Directory(&Root, Kind);

		let Manager = Hosted::Cache::Manager::Manager::New(
			&Directory,
			Hosted::Cache::Policy::CachePolicyRow::Persistent(),
		);

		let Key = Hosted::Cache::Key::Key::Of(
			"exception-test",
			Name,
			"producer",
			"source",
		)
		.expect("key");

		Manager.Write(&Key, &serde_json::json!({ "n":1 })).expect("entry");
	}

	let Fact = Hosted::Cache::Layout::Directory(
		&Root,
		Hosted::Cache::Layout::Kind::Fact,
	);

	std::fs::create_dir_all(&Fact).expect("fact directory");

	std::fs::write(Fact.join("records.redb"), b"redb").expect("fact store");

	let Rows = crate::Performance::Metrics::Cache::Layout::Rows(&Root);

	let Find = |Kind: &str| {
		Rows.iter()
			.find(|Each| Each.Kind == Kind)
			.expect("cache layout row")
	};

	let Scan_Row = Find("scan-cache");

	assert!(Scan_Row.Present);

	assert_eq!(Scan_Row.Entries, 1);

	assert_eq!(Scan_Row.Collects, 0);

	let Rest_Row = Find("rest-test-compile");

	assert!(Rest_Row.Present);

	assert_eq!(Rest_Row.Entries, 1);

	assert_eq!(Rest_Row.Collects, 0);

	let Fact_Row = Find("fact-cache");

	assert!(Fact_Row.Present);

	assert_eq!(Fact_Row.Entries, 0);

	assert_eq!(Fact_Row.Collects, 0);

	assert!(Fact_Row.Other >= 1);

	assert!(Fact_Row.Total_Bytes >= 4);

	let _ = std::fs::remove_dir_all(&Root);
}
