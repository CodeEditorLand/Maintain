//! # Gate: re-runnable checks over the shared models
//!
//! ## Contract
//!
//! - `Outcome`: one named gate result with `Name`, `Passed` and `Detail`.
//! - `Outcome::New(&str, Result<(), String>) -> Self`: build one outcome;
//!   success sets `Detail` to `"ok"` and failure copies the error text.
//! - `Fn() -> Vec<Outcome>`: run every shared-model gate and return one named
//!   outcome per check; `CatalogueCount` requires 48 addresses. The final
//!   gates are `CodegenCheck` (R19) and `WaterSelfcheck` (R19/R17: Water is
//!   the canonical inference owner and its Selfcheck must pass).
//! - `Shell::Fn(<LandRoot>) -> Vec<Outcome>`: check the explicit shell
//!   decisions (allowlisted `.sh` names, bash shebang, `bash` package
//!   invocations) and return one named outcome per check.
//! - `MUST` return a named outcome for every check and never stop at the first
//!   failure (mechanism: `Fn` pushes every `Outcome::New` call).
//! - Refuses a hidden failure: a failed check is an `Outcome` with
//!   `Passed:false` and the error detail (mechanism: `Outcome::New` match).
//!
//! ## Limits
//!
//! - Does not aggregate the outcomes into one pass/fail; the caller decides.
//! - Does not stop on a failing check or re-run it; every check runs once.
//! - Does not promise that `CatalogueCount` tracks the catalogue; the expected
//!   count 48 is a literal in this file.
//!
//! Because: a spike is closed by a re-runnable gate that prints a receipt
//! instead of prose.

use Compositional::Graph::Connective as Graph_Type;

use crate::Assembly;

pub mod Shell;

/// One named gate result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
	/// The check name.
	pub Name:String,

	/// Whether the check passed.
	pub Passed:bool,

	/// A short detail line.
	pub Detail:String,
}

impl Outcome {
	/// Build one outcome from a result.
	pub fn New(Name:&str, Result:Result<(), String>) -> Self {
		match Result {
			Ok(()) => {
				Self {
					Detail:String::from("ok"),

					Name:Name.to_string(),

					Passed:true,
				}
			},

			Err(Why) => {
				Self { Detail:Why, Name:Name.to_string(), Passed:false }
			},
		}
	}
}

/// Run every shared-model gate.
pub fn Fn() -> Vec<Outcome> {
	let mut Out = Vec::new();

	Out.push(Outcome::New("Catalogue", Composite::Catalogue::Validate()));

	Out.push(Outcome::New(
		"CatalogueCount",
		match Composite::Catalogue::Count() == 48 {
			true => Ok(()),

			false => {
				Err(format!(
					"catalogue has {} addresses, expected 48",
					Composite::Catalogue::Count()
				))
			},
		},
	));

	Out.push(Outcome::New(
		"AssemblyDeclaration",
		Assembly::Declaration().Check(),
	));

	Out.push(Outcome::New("AssemblyGraph", Assembly::Graph().map(|_| ())));

	Out.push(Outcome::New("ConnectiveFold", Connective_Fold()));

	Out.push(Outcome::New("FactoryManifest", Factory_Manifest()));

	Out.push(Outcome::New("CfgRoundTrip", Cfg_Round_Trip()));

	Out.push(Outcome::New("ProviderQualified", Provider_Qualified()));

	Out.push(Outcome::New("ReportMessage", Report_Message()));

	Out.push(Outcome::New("PulseRing", Pulse_Ring()));

	Out.push(Outcome::New("ErrorDeclarations", Error_Declarations()));

	Out.push(Outcome::New("ConnectiveRoundTrip", Connective_Round_Trip()));

	Out.push(Outcome::New("CellRoundTrip", Cell_Round_Trip()));

	Out.push(Outcome::New("ActivationRoundTrip", Activation_Round_Trip()));

	Out.push(Outcome::New("BuildRoundTrip", Build_Round_Trip()));

	Out.push(Outcome::New("CompositePure", Composite_Pure()));

	Out.push(Outcome::New("ReportWords", Report_Words()));

	Out.push(Outcome::New("PulseWatchSpan", Pulse_Watch_Span()));

	Out.push(Outcome::New("StoreDigest", Store_Digest()));

	Out.push(Outcome::New("Declarations", Declarations()));

	Out.push(Outcome::New("StoreEmit", Store_Emit()));

	Out.push(Outcome::New("CfgCheckLines", Cfg_Check_Lines()));

	Out.push(Outcome::New("AssemblyRoundTrip", Assembly_Round_Trip()));

	Out.push(Outcome::New("ReportErrorLine", Report_Error_Line()));

	Out.push(Outcome::New("FactoryLocal", Factory_Local()));

	Out.push(Outcome::New("CodegenCheck", Codegen_Check()));

	Out.push(Outcome::New("WaterSelfcheck", Water_Check()));

	Out.push(Outcome::New("WaterEmitCheck", Water_Emit_Check()));

	Out
}

/// Water's `Emit --Check` (R22): the committed
/// `Mountain/Configuration/Generated` tree must be what Water's generator would
/// write (emits to a temp tree and compares; ~410 files).
fn Water_Emit_Check() -> Result<(), String> {
	let LandRoot =
		crate::Runtime::Root::Fn().map_err(|Each| Each.to_string())?;

	let Mountain = LandRoot.join("Element/Mountain");

	let WaterDir = LandRoot.join("Element/Water/Target");

	let Program = Constructive::Binary::Fn("Water", &LandRoot, false);

	let MountainText = Mountain.to_string_lossy().into_owned();

	let WaterText = WaterDir.to_string_lossy().into_owned();

	let Output = std::process::Command::new(&Program)
		.arg("Emit")
		.arg("--Mountain")
		.arg(&MountainText)
		.arg("--WaterDir")
		.arg(&WaterText)
		.arg("--Check")
		.output()
		.map_err(|Each| format!("water emit-check failed to start: {Each}"))?;

	if Output.status.success() {
		return Ok(());
	}

	let Stdout = String::from_utf8_lossy(&Output.stdout);

	let Stderr = String::from_utf8_lossy(&Output.stderr);

	Err(format!(
		"water emit-check failed: {} {}",
		Stdout.trim(),
		Stderr.trim()
	))
}

/// `Water Selfcheck --WaterDir <LandRoot>/Element/Water/Target` (R19/R17):
/// Water owns canonical inference, so its selfcheck is part of the gate chain
/// alongside `CodegenCheck`.
fn Water_Check() -> Result<(), String> {
	let LandRoot =
		crate::Runtime::Root::Fn().map_err(|Each| Each.to_string())?;

	let Candidates = [
		LandRoot.join("Target").join("debug").join("Water"),

		LandRoot
			.join("Element")
			.join("Water")
			.join("Target")
			.join("debug")
			.join("Water"),
	];

	let Binary = Candidates
		.iter()
		.find(|Each| Each.is_file())
		.cloned()
		.ok_or_else(|| {
			format!(
				"Water binary missing; looked in {}",
				Candidates
					.iter()
					.map(|Each| Each.display().to_string())
					.collect::<Vec<_>>()
					.join(", ")
			)
		})?;

	let WaterDir = LandRoot.join("Element").join("Water").join("Target");

	let Output = std::process::Command::new(&Binary)
		.arg("Selfcheck")
		.arg("--WaterDir")
		.arg(&WaterDir)
		.output()
		.map_err(|Each| format!("Water Selfcheck failed to start: {Each}"))?;

	if Output.status.success() {
		return Ok(());
	}

	let Stdout = String::from_utf8_lossy(&Output.stdout);

	let Stderr = String::from_utf8_lossy(&Output.stderr);

	let Tail = |Text:&str| {
		Text.lines()
			.rev()
			.take(6)
			.collect::<Vec<_>>()
			.into_iter()
			.rev()
			.collect::<Vec<_>>()
			.join(" | ")
	};

	Err(format!(
		"Water Selfcheck failed ({}): {}{}{}",
		Output.status,
		Tail(&Stdout),
		if Tail(&Stderr).is_empty() { "" } else { " | stderr: " },
		Tail(&Stderr)
	))
}

/// `Maintain Codegen --Check` for every generator (R19): the committed trees
/// must be what the generator would write.
fn Codegen_Check() -> Result<(), String> {
	let LandRoot =
		crate::Runtime::Root::Fn().map_err(|Each| Each.to_string())?;

	let mut Changed:Vec<&str> = Vec::new();

	for (Name, Operation) in [
		("Product", crate::Codegen::Verb::Enum::Product),
		("Identity", crate::Codegen::Verb::Enum::Identity),
		("Sync", crate::Codegen::Verb::Enum::Sync),
		("Contract", crate::Codegen::Verb::Enum::Contract),
		("Tier", crate::Codegen::Verb::Enum::Tier),
		("SwallowRules", crate::Codegen::Verb::Enum::SwallowRules),
	] {
		let One = crate::Codegen::Run::Fn(&LandRoot, Operation, true)
			.map_err(|Each| format!("{Name}: {Each}"))?;

		if One {
			Changed.push(Name);
		}
	}

	match Changed.is_empty() {
		true => Ok(()),

		false => Err(format!(
			"codegen tree differs from the generator: {}",
			Changed.join(", ")
		)),
	}
}

/// Parse one `Factory::Local` table from source and require one entry.
fn Factory_Local() -> Result<(), String> {
	let Source = r#"
		L! {
			local M
			shape Gate(Value, At) = quote { (#Value).get(#At) };
		}
	"#;

	let Table = Factory::Local::Fn(Source)?;

	match Table.len() == 1 {
		true => Ok(()),

		false => Err(format!("expected one local table, got {}", Table.len())),
	}
}

/// Require empty cfg inputs to produce no emitted flags.
fn Store_Emit() -> Result<(), String> {
	match Store::Emit::Cfg_Flags_From(&[], &[]).is_empty() {
		true => Ok(()),

		false => Err(String::from("empty cfg inputs produced output")),
	}
}

/// Round-trip two cfg flags through `Check_Text` and `Parse_Check`.
fn Cfg_Check_Lines() -> Result<(), String> {
	let mut Set = Compositional::Cfg::Cfg::New();

	Set.Flag("alpha").Flag("beta");

	let Parsed = Compositional::Cfg::Cfg::Parse_Check(&Set.Check_Text())?;

	match Parsed.Len() == 2 && Parsed.Has("alpha") && Parsed.Has("beta") {
		true => Ok(()),

		false => Err(String::from("check lines did not parse back")),
	}
}

/// Round-trip the assembly declaration through text and require equal
/// normalised form and digest.
fn Assembly_Round_Trip() -> Result<(), String> {
	let Declaration = Assembly::Declaration();

	let Text = Declaration.Normalise().Text();

	let Parsed = Composite::Assembly::Parse(&Text)
		.ok_or_else(|| String::from("assembly text did not parse"))?;

	match Parsed == Declaration.Normalise()
		&& Parsed.Digest() == Declaration.Digest()
	{
		true => Ok(()),

		false => Err(String::from("assembly declaration did not round-trip")),
	}
}

/// Require `Evidential::Error_Line` to format the tab-separated error line.
fn Report_Error_Line() -> Result<(), String> {
	let Line = Evidential::Error_Line("E1", "gate-fail", "gate", "detail");

	match Line == "error	E1	gate-fail	gate	detail" {
		true => Ok(()),

		false => Err(format!("unexpected error line `{Line}`")),
	}
}

/// Parse one `Error` and one `Flag` declaration and require two rows.
fn Declarations() -> Result<(), String> {
	let Source = r#"
		Declare! { Error Gate { Code: "Land.Maintain.Gate.Pass", Message: "gate passes" } }
		Declare! { Flag Gate { Value: "on" } }
	"#;

	let Rows = Factory::Declaration::All(Source)?;

	match Rows.len() == 2 {
		true => Ok(()),

		false => Err(format!("expected two declarations, got {}", Rows.len())),
	}
}

/// Round-trip a folded graph through text, validate it, and check closure,
/// subgraph and merge.
fn Connective_Round_Trip() -> Result<(), String> {
	let Assembly = Compositional::Graph::Node::Assembly("Gate".to_string());

	let Material = Compositional::Graph::Node::Material("Check".to_string());

	let Graph = Graph_Type::Fold(
		vec![Assembly.clone(), Material.clone()],
		vec![Compositional::Graph::Connection::New(
			Assembly.clone(),
			Compositional::Graph::Edge::Uses,
			Material.clone(),
		)],
	)
	.map_err(|Why| Why.Text())?;

	Graph.Validate()?;

	let Parsed = Graph_Type::Parse(&Graph.Text()).map_err(|Why| Why.Text())?;

	M!(Guard(
		Parsed.Check_Digest(),
		String::from("parsed graph digest does not match")
	));

	if Graph.Closure(&Assembly).len() != 2 {
		return Err(String::from("closure missed a node"));
	}

	if Graph
		.Subgraph(&[Assembly.clone()])
		.map_err(|Why| Why.Text())?
		.Nodes
		.len()
		!= 1
	{
		return Err(String::from("subgraph kept the wrong nodes"));
	}

	let Merged = Graph.Merge(&Graph).map_err(|Why| Why.Text())?;

	match Merged.Nodes.len() == 2 {
		true => Ok(()),

		false => Err(String::from("merge changed the node count")),
	}
}

/// Round-trip a cell through text and require equal value and digest.
fn Cell_Round_Trip() -> Result<(), String> {
	let Cell = Compositional::Graph::Cell::New(
		"gate".to_string(),
		vec![Compositional::Graph::Port::New(
			"in",
			Compositional::Graph::Port_Direction::In,
			Compositional::Graph::Port_Kind::Token,
		)],
		vec![Compositional::Graph::Attribute::New("k", "v")],
		String::new(),
		String::new(),
	);

	Cell.Check()?;

	let Parsed = Compositional::Graph::Cell::Parse(&Cell.Text())
		.ok_or_else(|| String::from("cell did not parse"))?;

	match Parsed == Cell && Parsed.Digest() == Cell.Digest() {
		true => Ok(()),

		false => Err(String::from("cell did not round-trip")),
	}
}

/// Build a completed activation receipt and require it to pass its checks.
fn Activation_Round_Trip() -> Result<(), String> {
	let Activation = Operational::Activation::Activation::New(
		Operational::Activation::Cue::New(
			"gate.cell",
			Operational::Activation::Machine::Build,
		),
		Operational::Activation::Guard::New("allowed", true),
	);

	Activation.Check()?;

	let Attempt = Operational::Activation::Invocation::New(Activation);

	Attempt.Check()?;

	let Receipt = Operational::Activation::Receipt::New(
		Attempt,
		Operational::Activation::Outcome::Completed,
		"digest",
	);

	Receipt.Check()?;

	match Receipt.Passed() {
		true => Ok(()),

		false => Err(String::from("completed receipt did not pass")),
	}
}

/// Round-trip a build record through text and require equal text and digest.
fn Build_Round_Trip() -> Result<(), String> {
	let mut Build = Compositional::Build::Build::New();

	Build
		.Watch("Cargo.toml")
		.Watch_Env("LAND")
		.Set("KEY", "VALUE")
		.Flag("alpha")
		.Value("mode", "fast")
		.Check(&Compositional::Cfg::Capability_Name("gate"))
		.Warn("gate build");

	Build.Validate()?;

	let Parsed =
		Compositional::Build::Build::Parse(&Build.Text()).map_err(|Why| Why)?;

	match Parsed.Text() == Build.Text() && Parsed.Digest() == Build.Digest() {
		true => Ok(()),

		false => Err(String::from("build record did not round-trip")),
	}
}

/// Check coordinate join, delta reverse, seal verify and level depth.
fn Composite_Pure() -> Result<(), String> {
	let Coordinate = Composite::Coordinate::Coordinate::Parse("Core/Seal");

	Coordinate.Validate()?;

	if Coordinate.Join("Gate").Text() != "Core/Seal/Gate" {
		return Err(String::from("coordinate join is wrong"));
	}

	if Composite::Delta::Delta::Added(1).Reverse()
		!= Composite::Delta::Delta::Removed(1)
	{
		return Err(String::from("delta reverse is wrong"));
	}

	let Digest = Composite::Seal::Digest_Of("gate");

	M!(Guard(
		Composite::Seal::Verify("gate", &Digest),
		String::from("seal verify failed")
	));

	if Composite::Level::Level::Composite.Depth() != 0 {
		return Err(String::from("level depth is wrong"));
	}

	Ok(())
}

/// Round-trip every `Evidential::Word` and validate message text, code and id.
fn Report_Words() -> Result<(), String> {
	for Each in Evidential::Word::All() {
		if Evidential::Word::Parse(Each.Name()) != Some(Each) {
			return Err(format!("word `{}` did not round-trip", Each.Name()));
		}
	}

	Evidential::Message::Check("gate message is a single line")?;

	Evidential::Message::Code("Land.Maintain.Gate.Pass")?;

	Evidential::Message::ID("gate-pass")
}

/// Check span arithmetic and a `Pulse::Watch` match.
fn Pulse_Watch_Span() -> Result<(), String> {
	let One = Pulse::Span::New("gate", 1, 5);

	let Two = Pulse::Span::New("gate2", 4, 8);

	M!(Guard(
		One.Live() && One.Ticks() == 4 && One.Overlaps(&Two),
		String::from("span arithmetic is wrong")
	));

	let Entry = Pulse::Entry::New(Evidential::Word::Note, &["gate"]);

	let Watch = Pulse::Watch {
		Contains:Some("gat".to_string()),

		Word:Some(Evidential::Word::Note),
	};

	match Watch.Matches(&Entry) {
		true => Ok(()),

		false => Err(String::from("watch did not match entry")),
	}
}

/// Require the store digest of a string to equal the backplane digest.
fn Store_Digest() -> Result<(), String> {
	match Projective::File::Digest_Of("gate")
		== Compositional::Graph::Digest_Of("gate")
	{
		true => Ok(()),

		false => {
			Err(String::from("store digest differs from backplane digest"))
		},
	}
}

/// Parse one error declaration and require one row.
fn Error_Declarations() -> Result<(), String> {
	let Source = r#"
		Declare! { Error Gate { Code: "Land.Maintain.Gate.Pass", Message: "gate passes" } }
	"#;

	let Rows = Factory::Declaration::Errors(Source)?;

	match Rows.len() == 1 {
		true => Ok(()),

		false => {
			Err(format!("expected one error declaration, got {}", Rows.len()))
		},
	}
}

/// Round-trip a cfg set through validation, text and parse.
fn Cfg_Round_Trip() -> Result<(), String> {
	let mut Set = Compositional::Cfg::Cfg::New();

	Set.Flag("alpha").Value("mode", "fast");

	Set.Validate()?;

	let Parsed = Compositional::Cfg::Cfg::Parse(&Set.Text())?;

	match Parsed == Set {
		true => Ok(()),

		false => Err(String::from("cfg did not round-trip")),
	}
}

/// Check a qualified provider and require the provider list to be qualified.
fn Provider_Qualified() -> Result<(), String> {
	let Qualification =
		Composite::Qualification::New("Notation/Seal", "gate:receipt");

	Qualification.Check()?;

	let Provider = Composite::Provider::New(
		"GateProvider",
		"Notation/Seal",
		"Maintain::Gate",
		Qualification,
	);

	Provider.Check()?;

	Composite::Providers_Qualified(&[Provider])
}

/// Validate a message text, code and id.
fn Report_Message() -> Result<(), String> {
	Evidential::Message::Check("gate message is a single line")?;

	Evidential::Message::Code("Land.Maintain.Gate.Pass")?;

	Evidential::Message::ID("gate-pass")
}

/// Push three entries into a two-slot ring and require bound and drop count.
fn Pulse_Ring() -> Result<(), String> {
	let mut Ring = Pulse::Ring::New(2);

	Ring.Push(Evidential::Word::Note, &["one"]);

	Ring.Push(Evidential::Word::Note, &["two"]);

	Ring.Push(Evidential::Word::Note, &["three"]);

	match Ring.Len() == 2 && Ring.Dropped_Count() == 1 {
		true => Ok(()),

		false => Err(String::from("dev ring did not bound its entries")),
	}
}

/// Round-trip a manifest with one record and require its check.
fn Factory_Manifest() -> Result<(), String> {
	let mut Manifest = Factory::Report::Manifest::New();

	Manifest.Push(Factory::Report::Record::New(
		Evidential::Word::Expanded,
		"gate",
		0,
		"Source/Gate.rs:1:1",
		"Out/Gate.rs:1:1",
		"origin",
		"in",
		"out",
	));

	let Parsed = Factory::Report::Manifest::Parse(&Manifest.Text())?;

	match Parsed == Manifest {
		true => Parsed.Check(),

		false => Err(String::from("manifest did not round-trip")),
	}
}

/// Fold two nodes with one edge, validate, and require a matching digest.
fn Connective_Fold() -> Result<(), String> {
	let Graph = Graph_Type::Fold(
		vec![
			Compositional::Graph::Node::Assembly("Gate".to_string()),
			Compositional::Graph::Node::Material("Check".to_string()),
		],
		vec![Compositional::Graph::Connection::New(
			Compositional::Graph::Node::Assembly("Gate".to_string()),
			Compositional::Graph::Edge::Uses,
			Compositional::Graph::Node::Material("Check".to_string()),
		)],
	)
	.map_err(|Why| Why.Text())?;

	Graph.Validate()?;

	match Graph.Check_Digest() {
		true => Ok(()),

		false => {
			Err(String::from("folded graph digest does not match its text"))
		},
	}
}
