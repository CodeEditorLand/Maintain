//! Unit tests for `ToolsCore::CoverageMatrix`.

use std::path::{Path, PathBuf};

use super::{Check, Evaluate, Expected_Input_Digest, Run, Verify_At, Verify_Path};

const FIXTURE:&str = "# Coverage\n\n## Legend\n\n| Status | Meaning |\n| --- | --- |\n| Working | works |\n| Partial | partial |\n| Working (limits) | limits |\n| Working (always undefined) | folded |\n\n## 1. Operations\n\n### Alpha\u{2001}Group\n\n| Operation | Primary | Status |\n| --- | --- | --- |\n| `a.one` | x | Working |\n| `a.two` | x | Working (limits) |\n\n### Beta\n\n| Operation | Primary | Status |\n| --- | --- | --- |\n| `b.one` | x | Partial |\n\n## Coverage summary\n\nSummary: 3 operations.\n\n| Status | Operations |\n| --- | --- |\n| Working | 1 |\n| Partial | 1 |\n| Working (limits) | 1 |\n\n| Namespace group | Operations | Working | Working (limits) | Partial |\n| --- | --- | --- | --- | --- |\n| Alpha | 2 | 1 | 1 | 0 |\n| Beta | 1 | 0 | 0 | 1 |\n";

fn TempDirectory(Name:&str) -> PathBuf {
	static Next:std::sync::atomic::AtomicUsize =
		std::sync::atomic::AtomicUsize::new(0);

	TestSupport::Scratch::Dir::Fn(
		"land-coverage-matrix",
		&format!(
			"{Name}-{}",
			Next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
		),
	)
}

#[test]
fn ConsistentFixtureHasNoErrorsOrDrifts() {
	let Directory = TempDirectory("consistent");

	let Path = Directory.join("Matrix.md");

	std::fs::write(&Path, FIXTURE).expect("write fixture");

	let Evaluation = Evaluate(&Path);

	assert!(Evaluation.Errors.is_empty(), "{:?}", Evaluation.Errors);

	assert!(Evaluation.Drifts.is_empty(), "{:?}", Evaluation.Drifts);

	assert_eq!(Evaluation.Total, ContainerCount::New(3));

	assert_eq!(Evaluation.Groups.len(), 2);

	assert_eq!(Evaluation.Groups[0].Display, "Alpha");

	TestSupport::Scratch::Clean::Fn(&Directory);
}

#[test]
fn DriftIsDetectedAndFixedOnlyInDerivedTables() {
	let Directory = TempDirectory("drift");

	let Path = Directory.join("Matrix.md");

	std::fs::write(
		&Path,
		&FIXTURE.replace(
			"| `a.two` | x | Working (limits) |",
			"| `a.two` | x | Working |",
		),
	)
	.expect("write drifted fixture");

	assert!(!Evaluate(&Path).Drifts.is_empty());

	assert_eq!(Run(&Directory, Some(Path.clone()), true), 0);

	let After = Evaluate(&Path);

	assert!(After.Errors.is_empty(), "{:?}", After.Errors);

	assert!(After.Drifts.is_empty(), "{:?}", After.Drifts);

	let Fixed = std::fs::read_to_string(&Path).expect("read fixed");

	assert!(Fixed.contains("| Alpha | 2 | 2 | 0 | 0 |"));

	assert!(Fixed.contains("| Working | 2 |"));

	assert!(Fixed.contains("Summary: 3 operations."));

	TestSupport::Scratch::Clean::Fn(&Directory);
}

#[test]
fn DuplicateOperationIsAStructuralError() {
	let Directory = TempDirectory("duplicate");

	let Path = Directory.join("Matrix.md");

	std::fs::write(
		&Path,
		&FIXTURE.replace(
			"| `b.one` | x | Partial |",
			"| `b.one` | x | Partial |\n| `b.one` | x | Partial |",
		),
	)
	.expect("write fixture");

	assert!(
		Evaluate(&Path)
			.Errors
			.iter()
			.any(|Each| Each.contains("duplicate operation `b.one`"))
	);

	TestSupport::Scratch::Clean::Fn(&Directory);
}

#[test]
fn FixCacheSkipsUnchangedAndRepairsChangedDerivedTables() {
	let Directory = TempDirectory("fix-cache");

	let Path = Directory.join("Matrix.md");

	let Drifted = FIXTURE.replace(
		"| `a.two` | x | Working (limits) |",
		"| `a.two` | x | Working |",
	);

	std::fs::write(&Path, &Drifted).expect("write drifted fixture");

	assert_eq!(Run(&Directory, Some(Path.clone()), true), 0);

	let Fixed = std::fs::read_to_string(&Path).expect("read fixed");

	let Modified_At = std::fs::metadata(&Path)
		.and_then(|Each| Each.modified())
		.expect("fixed metadata");

	assert_eq!(Run(&Directory, Some(Path.clone()), true), 0);

	assert_eq!(std::fs::read_to_string(&Path).expect("read warm"), Fixed);

	assert_eq!(
		std::fs::metadata(&Path)
			.and_then(|Each| Each.modified())
			.expect("warm metadata"),
		Modified_At,
		"a cached --Fix run does not rewrite the matrix"
	);

	let Warm = Evaluate(&Path);

	assert!(Warm.Errors.is_empty(), "{:?}", Warm.Errors);

	assert!(Warm.Drifts.is_empty(), "{:?}", Warm.Drifts);

	assert_eq!(Warm.Total, ContainerCount::New(3), "derived operation count is preserved");

	assert_eq!(Warm.Groups.len(), 2, "namespace groups are preserved");

	assert_eq!(Verify_Path(&Path).expect("verified path"), (3, 2));

	let Tampered = Fixed.replacen(
		"| Alpha | 2 | 2 | 0 | 0 |",
		"| Alpha | 2 | 1 | 1 | 0 |",
		1,
	);

	assert_ne!(Tampered, Fixed);

	std::fs::write(&Path, &Tampered).expect("write tampered derived table");

	assert!(Verify_Path(&Path).is_err(), "drifted counts are refused");

	assert_eq!(Run(&Directory, Some(Path.clone()), true), 0);

	assert_eq!(std::fs::read_to_string(&Path).expect("read repaired"), Fixed);

	let Drifted_Again = Fixed.replacen(
		"| Alpha | 2 | 2 | 0 | 0 |",
		"| Alpha | 2 | 1 | 1 | 0 |",
		1,
	);

	std::fs::write(&Path, &Drifted_Again).expect("write drift for non-fix");

	assert_eq!(Run(&Directory, Some(Path.clone()), false), 1);

	assert_eq!(
		std::fs::read_to_string(&Path).expect("non-fix kept"),
		Drifted_Again
	);

	assert_eq!(Run(&Directory, Some(Path.clone()), true), 0);

	assert_eq!(std::fs::read_to_string(&Path).expect("refixed"), Fixed);

	if Hosted::Cache::Enabled::Fn() {
		let Metadata =
			Directory.join("Element/Maintain/GeneratorRegistry/Source/Library.rs");

		std::fs::create_dir_all(Metadata.parent().expect("metadata parent"))
			.expect("create metadata directory");

		std::fs::write(&Metadata, "one\n").expect("write metadata");

		let Input = |Directory:&Path| -> String {
			let Entry = Hosted::Stage::Cache::Manager_Of(Directory)
				.Entries()
				.into_iter()
				.find(|Each| {
					Each.Namespace == "maintain-coverage-matrix"
						&& Each.Name == "fix"
				})
				.expect("Fix marker");

			let Marker:Hosted::Stage::Cache::Marker =
				serde_json::from_value(Entry.Payload).expect("Fix marker payload");

			Marker.Input_Digest
		};

		assert_eq!(Run(&Directory, Some(Path.clone()), true), 0);

		let Before = Input(&Directory);

		std::fs::write(&Metadata, "two\n").expect("rewrite metadata");

		assert_eq!(Run(&Directory, Some(Path.clone()), true), 0);

		let After = Input(&Directory);

		assert_ne!(After, Before, "metadata change invalidates the Fix cache");

		assert_eq!(
			After,
			Expected_Input_Digest(&Directory, &Path).expect("expected digest")
		);

		assert!(
			Hosted::Stage::Cache::Manager_Of(&Directory)
				.Entries()
				.iter()
				.any(|Each| {
					Each.Namespace == "maintain-coverage-matrix"
						&& Each.Name == "fix"
				}),
			"Fix records its semantic stage marker"
		);
	}

	TestSupport::Scratch::Clean::Fn(&Directory);
}

fn Gap_Column(Name:&str, Value:Store::Derived::Value::DerivedValueEnum) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn { Name:Name.to_string(), Value }
}

fn Gap_Fact(ID:&str, Key:&str) -> Store::Upstream::VSCodeAPI::Type {
	Store::Upstream::VSCodeAPI::Type {
		ID:ID.to_string(),

		Plane:String::from("RendererExtHost"),

		Mechanism:String::from("vscode-api"),

		Key:Key.to_string(),

		Method:String::from("sample"),

		Signature:String::from("sample()"),

		Owner:String::new(),

		Provider:String::from("Unknown"),

		Source:String::from("vscode.d.ts"),

		Status:String::from("Derived"),

		Derivation:String::from("oxc:vscode-declared"),
	}
}

fn Gap_Surface(RowKind:&str, Surface:&str, Provider:&str) -> Store::Derived::Row::DerivedRowType {
	Store::Derived::Row::DerivedRowType {
		Kind:Store::Derived::Kind::DerivedKindEnum::Surface,

		Key:format!("{RowKind}/{Surface}"),

		Values:vec![
			Gap_Column("RowKind", Store::Derived::Value::DerivedValueEnum::Text(RowKind.to_string())),
			Gap_Column("Surface", Store::Derived::Value::DerivedValueEnum::Text(Surface.to_string())),
			Gap_Column("Provider", Store::Derived::Value::DerivedValueEnum::Text(Provider.to_string())),
			Gap_Column("State", Store::Derived::Value::DerivedValueEnum::Text(String::from("ProductTile"))),
		],

		Provenance:String::from("test"),

		Source_Digest:String::new(),
	}
}

fn Gap_Protocol(Surface:&str, Shape:&str, Reason:&str) -> Store::Derived::Row::DerivedRowType {
	Store::Derived::Row::DerivedRowType {
		Kind:Store::Derived::Kind::DerivedKindEnum::Protocol,

		Key:format!("Gap/{Surface}"),

		Values:vec![
			Gap_Column("RowKind", Store::Derived::Value::DerivedValueEnum::Text(String::from("Gap"))),
			Gap_Column("Surface", Store::Derived::Value::DerivedValueEnum::Text(Surface.to_string())),
			Gap_Column("Shape", Store::Derived::Value::DerivedValueEnum::Text(Shape.to_string())),
			Gap_Column("Reason", Store::Derived::Value::DerivedValueEnum::Text(Reason.to_string())),
		],

		Provenance:String::from("test"),

		Source_Digest:String::new(),
	}
}

fn Gap_Certificate() -> Store::Derived::Row::DerivedRowType {
	Store::Derived::Row::DerivedRowType {
		Kind:Store::Derived::Kind::DerivedKindEnum::ReactorConformanceCertificate,

		Key:String::from("Certificate/ExtHostRPC/MainThreadInteractiveShape\u{1f}RPC"),

		Values:vec![
			Gap_Column("Endpoint", Store::Derived::Value::DerivedValueEnum::Text(String::from("ExtHostRPC/MainThreadInteractiveShape"))),
			Gap_Column("Family", Store::Derived::Value::DerivedValueEnum::Text(String::from("RPC"))),
			Gap_Column("Checks", Store::Derived::Value::DerivedValueEnum::Unsigned(5)),
			Gap_Column("Failed", Store::Derived::Value::DerivedValueEnum::Unsigned(1)),
			Gap_Column("Unsupported", Store::Derived::Value::DerivedValueEnum::Unsigned(1)),
			Gap_Column("Gaps", Store::Derived::Value::DerivedValueEnum::Unsigned(2)),
		],

		Provenance:String::from("test"),

		Source_Digest:String::new(),
	}
}

fn Gap_Store(Name:&str) -> PathBuf {
	let Root = TempDirectory(Name);

	let Store_Path = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if let Some(Parent) = Store_Path.parent() {
		std::fs::create_dir_all(Parent).expect("create store directory");
	}

	Store::Lifecycle::Event::Write(&Store_Path, &[]).expect("create fact store");

	Root
}

#[test]
fn GapRegisterDerivesFactSurfaceAndCertificateRows() {
	let Root = Gap_Store("gap-derive");

	let Store_Path = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	Store::Upstream::VSCodeAPI::Write(
		&Store_Path,
		&[
			Gap_Fact("RendererExtHost/vscode-api/env.openExternal", "env.openExternal"),
			Gap_Fact("RendererExtHost/vscode-api/commands.executeCommand", "commands.executeCommand"),
		],
	)
	.expect("write vscode api facts");

	let Surface_Rows = vec![
		Gap_Surface("Generated", "VSCodeAPI/env/openExternal", "Passthrough"),
		Gap_Surface("Generated", "VSCodeAPI/commands/executeCommand", "Passthrough"),
		Gap_Surface("Override", "VSCodeAPI/commands/executeCommand", "Native"),
	];

	let Protocol_Rows = vec![Gap_Protocol(
		"ExtHostRPC/MainThreadInteractiveShape",
		"MainThreadInteractiveShape",
		"EmptyShapeMethods",
	)];

	let mut Rows = Surface_Rows.clone();

	Rows.extend(Protocol_Rows.clone());

	Rows.push(Gap_Certificate());

	Store::Derived::Publish::Fn(&Store_Path, &Rows).expect("publish derived rows");

	let Derived = super::GapRegister::Derive(&Root)
		.expect("derive gap register")
		.expect("store present");

	assert_eq!(Derived.len(), 3);

	assert_eq!(Derived[0].Body.Kind, "Conformance");

	assert_eq!(Derived[0].Body.ID, "Conformance/ExtHostRPC/MainThreadInteractiveShape/RPC");

	assert!(Derived[0].Body.Detail.contains("2 gap check(s)"), "{}", Derived[0].Body.Detail);

	assert_eq!(Derived[1].Body.Kind, "Protocol");

	assert_eq!(Derived[1].Body.ID, "RPC/ExtHostRPC/MainThreadInteractiveShape");

	assert!(Derived[1].Body.Detail.contains("EmptyShapeMethods"), "{}", Derived[1].Body.Detail);

	assert_eq!(Derived[2].Body.Kind, "VSCodeAPI");

	assert_eq!(Derived[2].Body.ID, "vscode.env.openExternal");

	assert!(Derived[2].Body.Detail.contains("Passthrough"), "{}", Derived[2].Body.Detail);

	assert!(!Derived.iter().any(|Row| Row.Body.ID.contains("executeCommand")));

	let Rendered = super::GapRegister::Render(&Derived);

	assert_eq!(Rendered.len(), 3);

	assert!(super::GapRegister::Compare(&Rendered, &Rendered).is_empty());

	let mut Tampered = Rendered.clone();

	Tampered[0][2].push_str(" stale");

	let Drift = super::GapRegister::Compare(&Tampered, &Rendered);

	assert!(Drift.iter().any(|Each| Each.contains("gap register")), "{Drift:?}");

	let Before = super::GapRegister::Input_Digest(&Root).expect("input digest");

	let mut Changed_Protocol = Protocol_Rows;

	Changed_Protocol.push(Gap_Protocol(
		"ExtHostRPC/MainThreadThemingShape",
		"MainThreadThemingShape",
		"EmptyShapeMethods",
	));

	Store::Derived::Publish::Fn(&Store_Path, &Changed_Protocol).expect("publish changed protocol");

	let After = super::GapRegister::Input_Digest(&Root).expect("changed input digest");

	assert_ne!(After, Before, "a derived row change invalidates the gap input");

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn GapRegisterTreatsAbsentSurfaceAsGap() {
	let Root = Gap_Store("gap-absent");

	let Store_Path = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	Store::Upstream::VSCodeAPI::Write(
		&Store_Path,
		&[Gap_Fact("RendererExtHost/vscode-api/window.showTextDocument", "window.showTextDocument")],
	)
	.expect("write vscode api facts");

	let Rows = vec![
		Gap_Surface("Generated", "VSCodeAPI/commands/executeCommand", "Native"),
		Gap_Protocol(
			"ExtHostRPC/MainThreadCommandsShape",
			"MainThreadCommandsShape",
			"NoDispatchRows",
		),
	];

	Store::Derived::Publish::Fn(&Store_Path, &Rows).expect("publish derived rows");

	let Derived = super::GapRegister::Derive(&Root)
		.expect("derive gap register")
		.expect("store present");

	let Target = Derived
		.iter()
		.find(|Row| Row.Body.ID == "vscode.window.showTextDocument")
		.expect("absent surface gap row");
	
	assert!(Target.Body.Detail.contains("Absent"), "{}", Target.Body.Detail);

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn GapRegisterRefusesMissingDerivedRows() {
	let Root = Gap_Store("gap-no-derived");

	let Store_Path = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	Store::Upstream::VSCodeAPI::Write(
		&Store_Path,
		&[Gap_Fact("RendererExtHost/vscode-api/env.openExternal", "env.openExternal")],
	)
	.expect("write vscode api facts");

	let Error = super::GapRegister::Derive(&Root).expect_err("missing derived rows refused");

	assert!(Error.contains("derived Surface rows are absent"), "{Error}");

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn GapRegisterReportsMissingStoreAsNone() {
	let Root = TempDirectory("gap-missing");

	assert!(super::GapRegister::Derive(&Root).expect("missing store is optional").is_none());

	assert!(super::GapRegister::Input_Digest(&Root).is_none());

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn CoverageMatrixFixesDerivedGapRegister() {
	let Root = Gap_Store("gap-matrix");

	let Store_Path = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	Store::Upstream::VSCodeAPI::Write(
		&Store_Path,
		&[Gap_Fact("RendererExtHost/vscode-api/env.openExternal", "env.openExternal")],
	)
	.expect("write vscode api facts");

	let Rows = vec![
		Gap_Surface("Generated", "VSCodeAPI/env/openExternal", "Passthrough"),
		Gap_Protocol(
			"ExtHostRPC/MainThreadInteractiveShape",
			"MainThreadInteractiveShape",
			"EmptyShapeMethods",
		),
	];

	Store::Derived::Publish::Fn(&Store_Path, &Rows).expect("publish derived rows");

	let Derived = super::GapRegister::Derive(&Root)
		.expect("derive gap register")
		.expect("store present");

	let Header = vec![
		String::from("Status"),
		String::from("Item"),
		String::from("Detail"),
	];

	let Table = super::Render(&Header, &super::GapRegister::Render(&Derived)).join("\n");

	let Matrix = format!("{FIXTURE}\n## 6. Gap register\n\n{Table}\n");

	let Path = Root.join("Documentation/GitHub/VSCode-API-Coverage-Matrix.md");

	std::fs::create_dir_all(Path.parent().expect("matrix parent")).expect("create matrix directory");

	std::fs::write(&Path, &Matrix).expect("write matrix");

	Verify_At(&Root, &Path).expect("consistent gap register");

	let Tampered = Matrix.replacen("evidence: `Derived.Protocol`", "evidence: `stale`", 1);

	assert_ne!(Tampered, Matrix);

	std::fs::write(&Path, &Tampered).expect("write tampered gap register");

	let Error = Verify_At(&Root, &Path).expect_err("stale gap register refused");

	assert!(Error.contains("gap register"), "{Error}");

	assert_eq!(Run(&Root, Some(Path.clone()), true), 0);

	assert_eq!(std::fs::read_to_string(&Path).expect("read fixed"), Matrix);

	Verify_At(&Root, &Path).expect("repaired gap register");

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn ParityGapContainerRowValidatesItsKind() {
	let Valid = super::GapRegister::Row_Of(
		"Protocol",
		String::from("RPC/Shape"),
		"Partial",
		String::from("detail"),
	);

	assert!(Valid.Validate().is_ok());

	assert_eq!(Valid.NoticeID, "ParityGap:RPC/Shape");

	assert_eq!(
		<super::GapRegister::ParityGapKind as Common::Notice::Kind>::Columns().to_vec(),
		vec!["Kind", "ID", "Status", "Detail"]
	);

	let Invalid = super::GapRegister::Row_Of(
		"Protocol",
		String::new(),
		"Partial",
		String::from("detail"),
	);

	assert!(Invalid.Validate().is_err(), "an empty parity-gap ID is refused");
}

use Common::Notice::ContainerCount;
