//! # Ownership::Tests: fixture tests for the ownership map and gate
//!
//! ## Contract
//!
//! - Each test builds a temporary Land-shaped root (no `Target` writes) and
//!   exercises one derivation, rendering, emission or gate refusal.
//! - `Fixture` cleans up its temporary root on drop.
//!
//! ## Limits
//!
//! - Fixture tests cover the ownership logic only; they do not run the real
//!   generators or compile the emitted projections.

use std::path::PathBuf;

struct Fixture {
	Root:PathBuf,
}

impl Fixture {
	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("land-ownership-{}-{Name}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).unwrap();

		Fixture { Root }
	}

	fn Write(&self, Relative:&str, Text:&str) {
		let At = self.Root.join(Relative);

		if let Some(Parent) = At.parent() {
			std::fs::create_dir_all(Parent).unwrap();
		}

		std::fs::write(At, Text).unwrap();
	}

	fn Ledger(&self, Producers:&[String]) {
		let Text = format!(
			"{{\"Schema\":\"Land.Generation/1\",\"Owners\":[],\"Generators\":[{}],\"Artifacts\":[]}}",
			Producers.join(",")
		);

		self.Write("Element/Maintain/Model/Generation.json", &Text);
	}
}

impl Drop for Fixture {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

fn Quoted(Items:&[&str]) -> String {
	let Parts:Vec<String> =
		Items.iter().map(|Each| format!("\"{Each}\"")).collect();

	Parts.join(",")
}

fn Generator(
	Owner:&str,

	ID:&str,

	Source:&str,

	Inputs:&[&str],

	Outputs:&[&str],
) -> String {
	format!(
		"{{\"ID\":\"{ID}\",\"Owner\":\"{Owner}\",\"Producer\":\"Maintain Test\",\"Source\":\"{Source}\",\"Version\":\"1\",\"Schema\":\"Land.Test/1\",\"Certificate\":\"\",\"Regen\":\"cargo run -q -p Maintain -- Test\",\"Policy\":\"CheckedIn\",\"Status\":\"Registered\",\"Model\":\"test\",\"Inputs\":[{}],\"Outputs\":[{}],\"Renderer\":\"Raw\",\"Effect\":\"test\",\"Gate\":\"Test\"}}",
		Quoted(Inputs),
		Quoted(Outputs)
	)
}

#[test]
fn Build_Maps_Declared_Artifact_To_Producer_Owner_And_Consumers() {
	let Fixture = Fixture::New("declared");

	Fixture.Ledger(&[Generator(
		"Maintain",
		"Maintain.Test.Generator",
		"Element/Maintain/Configuration/Source/Generator.rs",
		&["Element/Maintain/Model/Generation.json"],
		&["Element/Sky/Source/Generated/Alpha.ts"],
	)]);

	Fixture.Write(
		"Element/Maintain/Configuration/Source/Generator.rs",
		"pub fn Run() {}\n",
	);

	Fixture.Write(
		"Element/Sky/Source/Generated/Alpha.ts",
		"export const Alpha = 1;\n",
	);

	let Map = super::Collect::Build(&Fixture.Root).unwrap();

	let Row = Map
		.Artifacts
		.iter()
		.find(|Each| Each.Path == "Element/Sky/Source/Generated/Alpha.ts")
		.unwrap();

	assert_eq!(Row.Owner, "Maintain");

	assert_eq!(Row.Crate, "LibraryMaintain");

	assert_eq!(Row.Producer, "Maintain.Test.Generator");

	assert_eq!(Row.Host, "Sky");

	assert_eq!(Row.Format, "TypedTypeScript");

	assert_eq!(Row.Storage, "CheckedIn");

	assert!(Row.Consumers.iter().any(|Each| Each == "Sky"));

	assert!(Row.Consumers.iter().any(|Each| Each == "Maintain"));

	assert!(Map.Findings.is_empty());
}

#[test]
fn Check_Refuses_Artifact_Without_Producer() {
	let Fixture = Fixture::New("unowned");

	Fixture.Ledger(&[]);

	Fixture.Write(
		"Element/Sky/Source/Generated/Orphan.ts",
		"export const Orphan = 1;\n",
	);

	let Findings = super::Check::Findings(&Fixture.Root).unwrap();

	assert!(Findings.iter().any(|Each| {
		Each.Kind == super::Contract::Finding_Artifact_Without_Producer
			&& Each.Path == "Element/Sky/Source/Generated/Orphan.ts"
	}));
}

#[test]
fn Check_Refuses_Internal_JSON() {
	let Fixture = Fixture::New("json");

	Fixture.Ledger(&[Generator(
		"Maintain",
		"Maintain.Test.JSON",
		"Element/Maintain/Configuration/Source/Generator.rs",
		&["Element/Maintain/Model/Generation.json"],
		&["Element/Common/Configuration/Source/Generated/Data.json"],
	)]);

	Fixture.Write(
		"Element/Maintain/Configuration/Source/Generator.rs",
		"pub fn Run() {}\n",
	);

	Fixture.Write(
		"Element/Common/Configuration/Source/Generated/Data.json",
		"{}\n",
	);

	let Findings = super::Check::Findings(&Fixture.Root).unwrap();

	assert!(Findings.iter().any(|Each| {
		Each.Kind == super::Contract::Finding_Internal_JSON
			&& Each.Path
				== "Element/Common/Configuration/Source/Generated/Data.json"
	}));
}

#[test]
fn Check_Refuses_Write_Outside_Owned_Path() {
	let Fixture = Fixture::New("write");

	Fixture.Ledger(&[Generator(
		"Maintain",
		"Maintain.Test.Writer",
		"Element/Maintain/Configuration/Source/Writer.rs",
		&["Element/Maintain/Model/Generation.json"],
		&["Element/Sky/Source/Generated/Declared.rs"],
	)]);

	Fixture.Write(
		"Element/Maintain/Configuration/Source/Writer.rs",
		"pub fn Path() -> &'static str { \
		 \"Element/Sky/Source/Generated/Undeclared.rs\" }\n",
	);

	Fixture.Write(
		"Element/Sky/Source/Generated/Declared.rs",
		"pub const Declared:usize = 1;\n",
	);

	let Findings = super::Check::Findings(&Fixture.Root).unwrap();

	assert!(Findings.iter().any(|Each| {
		Each.Kind == super::Contract::Finding_Write_Outside_Owned_Path
			&& Each.Path == "Element/Sky/Source/Generated/Undeclared.rs"
			&& Each.Producer == "Maintain.Test.Writer"
	}));
}

#[test]
fn Check_Refuses_Consumer_Read_Undeclared() {
	let Fixture = Fixture::New("consumer");

	Fixture.Ledger(&[Generator(
		"Maintain",
		"Maintain.Test.Generator",
		"Element/Maintain/Configuration/Source/Generator.rs",
		&["Element/Maintain/Model/Generation.json"],
		&["Element/Sky/Source/Generated/Shared.ts"],
	)]);

	Fixture.Write(
		"Element/Maintain/Configuration/Source/Generator.rs",
		"pub fn Run() {}\n",
	);

	Fixture.Write(
		"Element/Sky/Source/Generated/Shared.ts",
		"export const Shared = 1;\n",
	);

	Fixture.Write(
		"Element/Mountain/Configuration/Source/Reader.rs",
		"pub const Text:&str = include_str!(\
		 \"Element/Sky/Source/Generated/Shared.ts\");\n",
	);

	let Findings = super::Check::Findings(&Fixture.Root).unwrap();

	assert!(Findings.iter().any(|Each| {
		Each.Kind == super::Contract::Finding_Consumer_Read_Undeclared
			&& Each.Path == "Element/Sky/Source/Generated/Shared.ts"
			&& Each.Consumer == "Mountain"
	}));
}

#[test]
fn Check_Accepts_Consumer_Declared_Through_Inputs() {
	let Fixture = Fixture::New("consumer-declared");

	Fixture.Ledger(&[
		Generator(
			"Water",
			"Water.Test.Generator",
			"Element/Maintain/Configuration/Source/Generator.rs",
			&["Element/Maintain/Model/Generation.json"],
			&["Element/Sky/Source/Generated/Shared.ts"],
		),
		Generator(
			"Maintain",
			"Maintain.Test.Reader",
			"Element/Maintain/Configuration/Source/Reader.rs",
			&["Element/Sky/Source/Generated/Shared.ts"],
			&[],
		),
	]);

	Fixture.Write(
		"Element/Maintain/Configuration/Source/Generator.rs",
		"pub fn Run() {}\n",
	);

	Fixture.Write(
		"Element/Maintain/Configuration/Source/Reader.rs",
		"pub const Text:&str = include_str!(\
		 \"Element/Sky/Source/Generated/Shared.ts\");\n",
	);

	Fixture.Write(
		"Element/Sky/Source/Generated/Shared.ts",
		"export const Shared = 1;\n",
	);

	let Findings = super::Check::Findings(&Fixture.Root).unwrap();

	assert!(!Findings.iter().any(|Each| {
		Each.Kind == super::Contract::Finding_Consumer_Read_Undeclared
	}));
}

#[test]
fn Render_Is_Deterministic_And_Typed() {
	let Fixture = Fixture::New("render");

	Fixture.Ledger(&[Generator(
		"Maintain",
		"Maintain.Test.Generator",
		"Element/Maintain/Configuration/Source/Generator.rs",
		&["Element/Maintain/Model/Generation.json"],
		&["Element/Sky/Source/Generated/Alpha.rs"],
	)]);

	Fixture.Write(
		"Element/Maintain/Configuration/Source/Generator.rs",
		"pub fn Run() {}\n",
	);

	Fixture.Write(
		"Element/Sky/Source/Generated/Alpha.rs",
		"pub const Alpha:usize = 1;\n",
	);

	let Map = super::Collect::Build(&Fixture.Root).unwrap();

	let Rust = super::Render::Rust(&Map).unwrap();

	let TypeScript = super::Render::TypeScript(&Map).unwrap();

	let TOML = super::Render::TOML(&Map).unwrap();

	assert_eq!(Rust, super::Render::Rust(&Map).unwrap());

	assert_eq!(TypeScript, super::Render::TypeScript(&Map).unwrap());

	assert_eq!(TOML, super::Render::TOML(&Map).unwrap());

	assert!(Rust.contains("pub static Artifacts:&[Artifact]"));

	assert!(Rust.contains("Land.Ownership/1"));

	assert!(TypeScript.contains("OwnershipArtifacts"));

	assert!(TOML.contains("Schema = \"Land.Ownership/1\""));

	assert!(TOML.contains("[[Artifacts]]"));
}

#[test]
fn Emit_Writes_Only_Changed_Projections() {
	let Fixture = Fixture::New("emit");

	Fixture.Ledger(&[Generator(
		"Maintain",
		"Maintain.Test.Generator",
		"Element/Maintain/Configuration/Source/Generator.rs",
		&["Element/Maintain/Model/Generation.json"],
		&["Element/Sky/Source/Generated/Alpha.rs"],
	)]);

	Fixture.Write(
		"Element/Maintain/Configuration/Source/Generator.rs",
		"pub fn Run() {}\n",
	);

	Fixture.Write(
		"Element/Sky/Source/Generated/Alpha.rs",
		"pub const Alpha:usize = 1;\n",
	);

	let First = super::Emit::Fn(&Fixture.Root).unwrap();

	assert_eq!(First.len(), 3);

	assert!(
		Fixture.Root.join(super::Contract::Rust_Projection_Relative).is_file()
	);

	assert!(
		Fixture
			.Root
			.join(super::Contract::TypeScript_Projection_Relative)
			.is_file()
	);

	assert!(
		Fixture.Root.join(super::Contract::Map_Artifact_Relative).is_file()
	);

	let Second = super::Emit::Fn(&Fixture.Root).unwrap();

	assert!(Second.is_empty());

	let Stale = super::Emit::Check(&Fixture.Root).unwrap();

	assert!(Stale.is_empty());
}

#[test]
fn Check_Blocks_Declared_Internal_JSON_And_New_Orphan() {
	let Fixture = Fixture::New("internal-json-blocking");

	Declared_JSON(&Fixture);

	Fixture.Write(
		"Element/Sky/Source/Generated/NewOrphan.ts",
		"export const NewOrphan = 1;\n",
	);

	let Findings = super::Check::Findings(&Fixture.Root).unwrap();

	assert!(Findings.iter().any(|Each| {
		Each.Kind == super::Contract::Finding_Internal_JSON
			&& Each.Path == INTERNAL_JSON_PATH
	}));

	let Blocking = super::Check::Blocking(&Fixture.Root).unwrap();

	assert!(
		Blocking.iter().any(|Each| Each.Path == INTERNAL_JSON_PATH),
		"internal JSON has no legacy ratchet and must block"
	);

	assert!(Blocking.iter().any(|Each| {
		Each.Path == "Element/Sky/Source/Generated/NewOrphan.ts"
	}));

	let Error = super::Check::Fn(&Fixture.Root).unwrap_err();

	assert!(Error.contains(INTERNAL_JSON_PATH));

	assert!(Error.contains("Element/Sky/Source/Generated/NewOrphan.ts"));
}

#[test]
fn Check_Allows_Clean_Declared_Projections() {
	let Fixture = Fixture::New("clean");

	Fixture.Ledger(&[Generator(
		"Maintain",
		"Maintain.Test.Generator",
		"Element/Maintain/Configuration/Source/Generator.rs",
		&["Element/Maintain/Model/Generation.json"],
		&["Element/Sky/Source/Generated/Alpha.ts"],
	)]);

	Fixture.Write(
		"Element/Maintain/Configuration/Source/Generator.rs",
		"pub fn Run() {}\n",
	);

	Fixture.Write(
		"Element/Sky/Source/Generated/Alpha.ts",
		"export const Alpha = 1;\n",
	);

	let Findings = super::Check::Findings(&Fixture.Root).unwrap();

	assert!(Findings.is_empty(), "findings: {Findings:?}");

	assert!(super::Check::Blocking(&Fixture.Root).unwrap().is_empty());

	assert!(super::Check::Fn(&Fixture.Root).is_ok());
}

#[test]
fn Validate_Reports_Internal_JSON_As_Error_Without_Ratchet() {
	let Fixture = Fixture::New("validate-json");

	Declared_JSON(&Fixture);

	let Options = crate::Validate::Options::Struct {
		Root:Some(Fixture.Root.clone()),

		..Default::default()
	};

	let Report = super::Check::Validate(&Options);

	assert!(Report.Results.iter().any(|Each| {
		Each.Level == crate::Validate::Report::Level::Error
			&& Each.Check.contains(INTERNAL_JSON_PATH)
	}));

	assert!(!Report.Results.iter().any(|Each| {
		Each.Level == crate::Validate::Report::Level::Warning
			&& Each.Check.contains("ratcheted legacy")
	}));
}

#[test]
fn Write_Reference_Resolves_Source_Relative_Literal_To_Declared_Output() {
	let Fixture = Fixture::New("relative-write");

	Fixture.Ledger(&[Generator(
		"Maintain",
		"Maintain.Test.Relative",
		"Element/Maintain/Configuration/Source/Writer.rs",
		&["Element/Maintain/Model/Generation.json"],
		&["Element/Maintain/Configuration/Source/Generated/Alpha.rs"],
	)]);

	Fixture.Write(
		"Element/Maintain/Configuration/Source/Writer.rs",
		"pub fn Path() -> &'static str { \"Generated/Alpha.rs\" }\n",
	);

	Fixture.Write(
		"Element/Maintain/Configuration/Source/Generated/Alpha.rs",
		"pub const Alpha:usize = 1;\n",
	);

	let Findings = super::Check::Findings(&Fixture.Root).unwrap();

	assert!(
		!Findings.iter().any(|Each| {
			Each.Kind == super::Contract::Finding_Write_Outside_Owned_Path
		}),
		"relative literal must resolve to the declared output: {Findings:?}"
	);
}

#[test]
fn Write_Reference_Refuses_Source_Relative_Literal_Outside_Owned_Paths() {
	let Fixture = Fixture::New("relative-write-drift");

	Fixture.Ledger(&[Generator(
		"Maintain",
		"Maintain.Test.Relative",
		"Element/Maintain/Configuration/Source/Writer.rs",
		&["Element/Maintain/Model/Generation.json"],
		&["Element/Maintain/Configuration/Source/Generated/Alpha.rs"],
	)]);

	Fixture.Write(
		"Element/Maintain/Configuration/Source/Writer.rs",
		"pub fn Path() -> &'static str { \"Generated/Undeclared.rs\" }\n",
	);

	Fixture.Write(
		"Element/Maintain/Configuration/Source/Generated/Alpha.rs",
		"pub const Alpha:usize = 1;\n",
	);

	let Findings = super::Check::Findings(&Fixture.Root).unwrap();

	assert!(Findings.iter().any(|Each| {
		Each.Kind == super::Contract::Finding_Write_Outside_Owned_Path
			&& Each.Path == "Generated/Undeclared.rs"
	}));
}

#[test]
fn Ratchet_Is_Sorted_Unique_And_Shrink_Only() {
	let Accepted = super::Ratchet::Accepted;

	assert_eq!(
		Accepted.len(),
		0,
		"shrink-only ratchet: no legacy findings remain; \
		 never add an entry to silence a new finding"
	);

	for Pair in Accepted.windows(2) {
		assert!(
			Pair[0] < Pair[1],
			"ratchet entries must be sorted and unique: {:?} then {:?}",
			Pair[0],
			Pair[1]
		);
	}
}

const INTERNAL_JSON_PATH:&str =
	"Element/Common/Configuration/Source/Generated/Internal.json";

/// One declared internal JSON output fixture; it must now block because the
/// shrink-only ratchet is empty.
fn Declared_JSON(Fixture:&Fixture) {
	Fixture.Ledger(&[Generator(
		"Mountain",
		"Mountain.Test.InternalJSON",
		"Element/Maintain/Configuration/Source/Generator.rs",
		&["Element/Maintain/Model/Generation.json"],
		&[INTERNAL_JSON_PATH],
	)]);

	Fixture.Write(
		"Element/Maintain/Configuration/Source/Generator.rs",
		"pub fn Run() {}\n",
	);

	Fixture.Write(INTERNAL_JSON_PATH, "{}\n");
}
