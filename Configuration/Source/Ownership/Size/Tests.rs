//! # Ownership::Size::Tests: fixture tests for relative size budgets and baseline validation
//!
//! ## Contract
//!
//! - Pure evaluation tests cover unexplained growth, within-tolerance growth,
//!   explained growth, exceeded allowances, invalid/expired allowances and
//!   tampered/unknown baseline rows.
//! - One temporary-root fixture exercises measurement classification across
//!   generated Rust/TS, manifests, bundles, packages, databases and shared
//!   cache outputs without touching `Target` of the real checkout.
//!
//! ## Limits
//!
//! - Fixture tests cover size measurement/evaluation only; they do not run
//!   generators, builds, bundles or the real `Ownership --AcceptSizeBaseline`.

fn Entry_Of(
	Category: super::Model::Category,

	ID: &str,

	Bytes: u64,
) -> super::Model::Entry {
	super::Model::Entry {
		Category,

		ID: ID.to_string(),

		Owner: String::new(),

		Producer: String::new(),

		Bytes,

		Files: 1,

		Evaluation: None,

		Explained: false,

		Detail: String::new(),
	}
}

fn Allowance_Of(
	Category: super::Model::Category,

	ID: &'static str,

	Maximum_Basis_Points: u32,

	Reason: &'static str,

	Expires: &'static str,
) -> super::Allowance::Allowance {
	super::Allowance::Allowance {
		Category,

		ID,

		Maximum_Basis_Points,

		Reason,

		Expires,
	}
}

#[test]
fn Evaluate_Flags_Unexplained_Growth_And_Accepts_Explained_Allowance() {
	let Baseline = super::Baseline::Build(&[Entry_Of(
		super::Model::Category::GeneratedRust,
		"Maintain.Test",
		1000,
	)]);

	let (Within, No_Findings) = super::Check::Evaluate(
		&Baseline,
		&[Entry_Of(
			super::Model::Category::GeneratedRust,
			"Maintain.Test",
			1040,
		)],
		&[],
		"2026-12-29",
	);

	assert!(No_Findings.is_empty());

	assert_eq!(
		Within[0].Evaluation.as_ref().map(|Each| Each.Verdict),
		Some(Hosted::Stage::Budget::Verdict::Within)
	);

	let (Regressed, Findings) = super::Check::Evaluate(
		&Baseline,
		&[Entry_Of(
			super::Model::Category::GeneratedRust,
			"Maintain.Test",
			1080,
		)],
		&[],
		"2026-12-29",
	);

	assert_eq!(
		Regressed[0].Evaluation.as_ref().map(|Each| Each.Verdict),
		Some(Hosted::Stage::Budget::Verdict::Regressed)
	);

	assert!(
		Findings.iter().any(|Each| Each.Kind == "SizeRegressionUnexplained")
	);

	let Allowed = [Allowance_Of(
		super::Model::Category::GeneratedRust,
		"Maintain.Test",
		2000,
		"planned schema growth",
		"2099-01-01",
	)];

	let (Explained, No_Findings) = super::Check::Evaluate(
		&Baseline,
		&[Entry_Of(
			super::Model::Category::GeneratedRust,
			"Maintain.Test",
			1150,
		)],
		&Allowed,
		"2026-12-29",
	);

	assert!(No_Findings.is_empty());

	assert!(Explained[0].Explained);

	let (Exceeded, Findings) = super::Check::Evaluate(
		&Baseline,
		&[Entry_Of(
			super::Model::Category::GeneratedRust,
			"Maintain.Test",
			1300,
		)],
		&Allowed,
		"2026-12-29",
	);

	assert!(!Exceeded[0].Explained);

	assert!(
		Findings
			.iter()
			.any(|Each| Each.Kind == "SizeRegressionExceedsAllowance")
	);

	let Expired = [Allowance_Of(
		super::Model::Category::GeneratedRust,
		"Maintain.Test",
		2000,
		"expired growth",
		"2000-01-01",
	)];

	let (_, Findings) = super::Check::Evaluate(
		&Baseline,
		&[Entry_Of(
			super::Model::Category::GeneratedRust,
			"Maintain.Test",
			1080,
		)],
		&Expired,
		"2026-12-29",
	);

	assert!(Findings.iter().any(|Each| Each.Kind == "SizeAllowanceExpired"));

	assert!(
		Findings.iter().any(|Each| Each.Kind == "SizeRegressionUnexplained")
	);
}

#[test]
fn Baseline_Rejects_Tampered_Digest_And_Unknown_Category() {
	let Rows = &[("generated-rust", "Maintain.Test", 1000u64)];

	let Entries = &[super::Model::Baseline_Entry {
		Category: super::Model::Category::GeneratedRust,

		ID: String::from("Maintain.Test"),

		Bytes: 1000,
	}];

	let Digest = super::Baseline::Digest_Of(Entries);

	let Baseline = super::Baseline::From_Rows(
		super::Contract::Baseline_Schema,
		super::Contract::Domain,
		super::Contract::Version,
		&Digest,
		Rows,
	)
	.expect("valid baseline");

	assert_eq!(Baseline.Entries.len(), 1);

	assert!(
		super::Baseline::From_Rows(
			super::Contract::Baseline_Schema,
			super::Contract::Domain,
			super::Contract::Version,
			"tampered",
			Rows,
		)
		.is_err()
	);

	let Unknown = &[("unknown-category", "Maintain.Test", 1u64)];

	assert!(
		super::Baseline::From_Rows(
			super::Contract::Baseline_Schema,
			super::Contract::Domain,
			super::Contract::Version,
			&Digest,
			Unknown,
		)
		.is_err()
	);

	let Unsorted = &[
		("generated-rust", "Maintain.B", 1u64),
		("generated-rust", "Maintain.A", 1u64),
	];

	assert!(
		super::Baseline::From_Rows(
			super::Contract::Baseline_Schema,
			super::Contract::Domain,
			super::Contract::Version,
			&Digest,
			Unsorted,
		)
		.is_err()
	);
}

#[test]
fn Category_All_Labels_Parse_And_Tolerance_Are_Closed() {
	let Expected = [
		"generated-rust",
		"generated-typescript",
		"manifest",
		"bundle",
		"package",
		"database",
		"cache",
	];

	assert_eq!(super::Model::Category::All.len(), Expected.len());

	for (Category, Label) in super::Model::Category::All.iter().zip(Expected) {
		assert_eq!(Category.Label(), Label);

		assert_eq!(super::Model::Category::Parse(Label), Some(*Category));

		assert!(Category.Tolerance_Basis_Points() > 0);
	}

	assert_eq!(super::Model::Category::Parse("unknown-category"), None);
}

/// Decode the compact baseline projection back into owned entry rows.
fn Decode_Entries(Text: &str) -> Vec<(String, String, u64)> {
	let Between = |Start: &str, End: &str| -> String {
		let From = Text.find(Start).expect("start marker") + Start.len();

		let Rest = &Text[From..];

		let To = Rest.find(End).expect("end marker");

		Rest[..To].to_string()
	};

	let Strings: Vec<String> = Between("const STRINGS: &[&str] = &[", "];")
		.lines()
		.map(str::trim)
		.filter(|Line| !Line.is_empty())
		.map(|Line| {
			serde_json::from_str::<String>(Line.trim_end_matches(','))
				.expect("pool string")
		})
		.collect();

	let Column = |Name: &str| -> Vec<usize> {
		let Marker = format!("const {Name}: &[");

		let From = Text.find(&Marker).expect("column marker") + Marker.len();

		let Rest = &Text[From..];

		let Body =
			Rest.split_once("= &[").map(|(_, Each)| Each).expect("column body");

		let To = Body.find("];").expect("column end");

		Body[..To]
			.split(|Character: char| !Character.is_ascii_digit())
			.filter(|Part| !Part.is_empty())
			.map(|Part| Part.parse::<usize>().expect("column index"))
			.collect()
	};

	let Category = Column("CATEGORY");

	let ID = Column("ID");

	let Bytes = Column("BYTES");

	Category
		.iter()
		.enumerate()
		.map(|(Index, Category)| {
			(
				Strings[*Category].clone(),
				Strings[ID[Index]].clone(),
				Bytes[Index] as u64,
			)
		})
		.collect()
}

#[test]
fn Projection_Renders_Compact_Pooled_Entries() {
	let Baseline = super::Model::Baseline {
		Schema: String::from(super::Contract::Baseline_Schema),

		Domain: String::from(super::Contract::Domain),

		Version: String::from(super::Contract::Version),

		Entries: vec![
			super::Model::Baseline_Entry {
				Category: super::Model::Category::GeneratedRust,

				ID: String::from("Maintain.Alpha"),

				Bytes: 1234,
			},
			super::Model::Baseline_Entry {
				Category: super::Model::Category::Manifest,

				ID: String::from("Cargo.toml"),

				Bytes: 99,
			},
			super::Model::Baseline_Entry {
				Category: super::Model::Category::GeneratedRust,

				ID: String::from("Maintain.Beta"),

				Bytes: 4321,
			},
		],

		Digest: String::from("digest"),
	};

	let Projection = super::Render::Projection(&Baseline);

	assert!(Projection.contains("const STRINGS: &[&str] = &["));

	assert!(Projection.contains("const CATEGORY: &[u16] = &["));

	assert!(Projection.contains("const BYTES: &[u64] = &["));

	assert!(Projection.contains(
		"const fn Build_Entries() -> [(&'static str, &'static str, u64); 3] {"
	));

	assert!(Projection.contains(
		"pub static Entries: &[(&str, &str, u64)] = &Build_Entries();"
	));

	assert!(!Projection.contains("(\"generated-rust\","));

	assert_eq!(Projection.matches("\t\"generated-rust\",\n").count(), 1);

	assert_eq!(Projection.matches("\t\"Maintain.Alpha\",\n").count(), 1);

	assert_eq!(
		Decode_Entries(&Projection),
		vec![
			(
				String::from("generated-rust"),
				String::from("Maintain.Alpha"),
				1234u64,
			),
			(String::from("manifest"), String::from("Cargo.toml"), 99u64,),
			(
				String::from("generated-rust"),
				String::from("Maintain.Beta"),
				4321u64,
			),
		]
	);
}

#[test]
fn Allowance_Rejects_Missing_Reason_Invalid_Expiry_And_Expired_Rows() {
	let Rows = &[
		Allowance_Of(
			super::Model::Category::GeneratedRust,
			"Maintain.MissingReason",
			2000,
			"",
			"2099-01-01",
		),
		Allowance_Of(
			super::Model::Category::GeneratedRust,
			"Maintain.InvalidExpiry",
			2000,
			"reason",
			"not-a-date",
		),
		Allowance_Of(
			super::Model::Category::GeneratedRust,
			"Maintain.Expired",
			2000,
			"reason",
			"2000-01-01",
		),
		Allowance_Of(
			super::Model::Category::GeneratedRust,
			"Maintain.BelowTolerance",
			100,
			"reason",
			"2099-01-01",
		),
		Allowance_Of(
			super::Model::Category::GeneratedRust,
			"Maintain.Duplicate",
			2000,
			"reason",
			"2099-01-01",
		),
		Allowance_Of(
			super::Model::Category::GeneratedRust,
			"Maintain.Duplicate",
			2000,
			"reason",
			"2099-01-01",
		),
	];

	let Findings = super::Allowance::Validate(Rows, "2026-12-29");

	let Kinds: BBTreeSet<&str> =
		Findings.iter().map(|Each| Each.Kind.as_str()).collect();

	for Kind in [
		"SizeAllowanceMissingReason",
		"SizeAllowanceInvalidExpiry",
		"SizeAllowanceExpired",
		"SizeAllowanceBelowTolerance",
		"SizeAllowanceDuplicate",
	] {
		assert!(Kinds.contains(Kind), "missing finding kind {Kind}");
	}

	assert!(super::Allowance::Is_Usable(&Rows[4], "2026-12-29"));

	assert!(!super::Allowance::Is_Usable(&Rows[0], "2026-12-29"));
}

struct Fixture {
	Root: PathBuf,
}

impl Fixture {
	fn New(Name: &str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("land-size-{}-{Name}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).unwrap();

		Fixture { Root }
	}

	fn Write(&self, Relative: &str, Bytes: usize) {
		let At = self.Root.join(Relative);

		if let Some(Parent) = At.parent() {
			std::fs::create_dir_all(Parent).unwrap();
		}

		std::fs::write(&At, vec![b'x'; Bytes]).unwrap();
	}

	fn Text(&self, Relative: &str, Text: &str) {
		let At = self.Root.join(Relative);

		if let Some(Parent) = At.parent() {
			std::fs::create_dir_all(Parent).unwrap();
		}

		std::fs::write(&At, Text).unwrap();
	}
}

impl Drop for Fixture {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

fn Artifact_Of(
	Path: &str,

	Format: &str,

	Producer: &str,

	Owner: &str,
) -> crate::Ownership::Model::Artifact {
	crate::Ownership::Model::Artifact {
		Path: Path.to_string(),

		Kind: String::from("File"),

		Owner: Owner.to_string(),

		Crate: String::new(),

		Host: String::new(),

		Producer: Producer.to_string(),

		Consumers: Vec::new(),

		Storage: String::from("CheckedIn"),

		Format: Format.to_string(),

		Freshness: String::new(),

		Certificate: String::new(),

		Gate: String::new(),

		Declared: true,

		Exists: true,
	}
}

#[test]
fn Collect_Classifies_Generated_Artifacts_Bundles_Packages_Databases_And_Cache()
{
	let Fixture = Fixture::New("classify");

	Fixture.Text("Cargo.toml", "[workspace]\nmembers = []\n");

	Fixture.Text("Element/Common/package.json", "{}");

	Fixture.Write("Element/Common/TypeScript/Generated/Table.ts", 120);

	Fixture.Write(".config/land/generated/example.toml", 40);

	Fixture.Write("Element/Sky/Target/Static/bundle.js", 60);

	Fixture.Write("Element/Rest/Target/Microsoft/VSCode/out/package.js", 80);

	Fixture.Write("Target/Knowledge.redb", 100);

	Fixture.Write("Target/build-reactor/emit-cache/entry.bin", 30);

	Fixture.Write("Target/build-reactor/fact-cache/records.redb", 50);

	let Map = crate::Ownership::Model::Map {
		Schema: String::from("Land.Ownership/1"),

		Generator: String::from("test"),

		Producers: Vec::new(),

		Artifacts: vec![
			Artifact_Of(
				"Element/Common/TypeScript/Generated/Table.ts",
				"TypedTypeScript",
				"Maintain.Test",
				"Common",
			),
			Artifact_Of(
				".config/land/generated/example.toml",
				"TOML",
				"Maintain.Test",
				"Maintain",
			),
		],

		Findings: Vec::new(),
	};

	let Report = super::Collect::Report_From_Map(&Fixture.Root, &Map)
		.expect("size report");

	assert!(
		Report.Entries.iter().all(|Each| Each.Evaluation.is_none()),
		"fixture entries are additive against the compiled baseline"
	);

	let Has = |Category: super::Model::Category, ID: &str, Bytes: u64| {
		Report.Entries.iter().any(|Each| {
			Each.Category == Category && Each.ID == ID && Each.Bytes == Bytes
		})
	};

	assert!(Has(
		super::Model::Category::GeneratedTypeScript,
		"Maintain.Test",
		120
	));

	assert!(Has(super::Model::Category::Manifest, "Maintain.Test", 40));

	assert!(Has(
		super::Model::Category::Manifest,
		"Element/Common/package.json",
		2
	));

	assert!(Has(
		super::Model::Category::Bundle,
		"Element/Sky/Target/Static",
		60
	));

	assert!(Has(super::Model::Category::Package, "rest/out", 80));

	assert!(Has(
		super::Model::Category::Database,
		"Target/Knowledge.redb",
		100
	));

	if Hosted::Environment::Read::String("LAND_SHARED_CACHE").is_none() {
		assert!(Has(
			super::Model::Category::Cache,
			"SharedCache/emit-cache",
			30
		));

		assert!(Has(
			super::Model::Category::Database,
			"SharedCache/fact-cache",
			50
		));
	}

	assert_eq!(
		super::Collect::Category_Of("TypedRust", "x.rs"),
		super::Model::Category::GeneratedRust
	);

	assert_eq!(
		super::Collect::Category_Of("Binary", "x.redb"),
		super::Model::Category::Database
	);

	assert_eq!(
		super::Collect::Category_Of("TOML", "x.toml"),
		super::Model::Category::Manifest
	);

	assert_eq!(
		Report.Totals().get(&"generated-typescript").copied(),
		Some(120)
	);
}

#[test]
fn Evaluate_Ignores_Stale_Baseline_Rows_And_Reports_New_Entries_Additively() {
	let Baseline = super::Baseline::Build(&[Entry_Of(
		super::Model::Category::GeneratedRust,
		"Maintain.Removed",
		1000,
	)]);

	let (Entries, Findings) = super::Check::Evaluate(
		&Baseline,
		&[Entry_Of(super::Model::Category::GeneratedRust, "Maintain.New", 500)],
		&[],
		"2026-12-29",
	);

	assert!(Findings.is_empty());

	assert_eq!(Entries.len(), 1);

	assert_eq!(Entries[0].ID, "Maintain.New");

	assert!(Entries[0].Detail.contains("new entry"));

	assert!(!Entries.iter().any(|Each| Each.ID == "Maintain.Removed"));
}

#[test]
fn Baseline_Manifest_Path_Rows_Exist_On_Disk() {
	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

	let Baseline = super::Baseline::Read(&Root)
		.expect("checked-in size baseline readable")
		.expect("checked-in size baseline present");

	let Missing: Vec<&str> = Baseline
		.Entries
		.iter()
		.filter(|Each| {
			Each.Category == super::Model::Category::Manifest
				&& Each.ID.contains('/')
				&& !Root.join(Each.ID.as_str()).is_file()
		})
		.map(|Each| Each.ID.as_str())
		.collect();

	assert!(
		Missing.is_empty(),
		"stale size baseline manifest paths must be pruned via Ownership --AcceptSizeBaseline: {Missing:?}"
	);
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeSet;
