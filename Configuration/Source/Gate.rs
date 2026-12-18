//! # Gate: re-runnable checks over the shared models
//!
//! ## What this is
//!
//! A small set of validation gates that can be run from the CLI without
//! touching the filesystem: the Composite catalogue shape, Maintain's own
//! assembly declaration and graph, and a Connective round-trip smoke check.
//!
//! ## Why it exists
//!
//! A spike is closed by a re-runnable gate, not by prose. These checks give
//! the shared models a single place to be re-verified and a receipt to print.
//!
//! ## What it refuses
//!
//! - A hidden failure: every check returns a named outcome.
//! - A partial pass: one failed check fails the gate.

use Connective::Connective as Graph_Type;

use crate::Assembly;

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
					Name:Name.to_string(),

					Passed:true,

					Detail:String::from("ok"),
				}
			},

			Err(Why) => {
				Self { Name:Name.to_string(), Passed:false, Detail:Why }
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

	Out
}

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

fn Store_Emit() -> Result<(), String> {
	match Store::Emit::Cfg_Flags_From(&[], &[]).is_empty() {
		true => Ok(()),

		false => Err(String::from("empty cfg inputs produced output")),
	}
}

fn Cfg_Check_Lines() -> Result<(), String> {
	let mut Set = Connective::Cfg::Cfg::New();

	Set.Flag("alpha").Flag("beta");

	let Parsed = Connective::Cfg::Cfg::Parse_Check(&Set.Check_Text())?;

	match Parsed.Len() == 2 && Parsed.Has("alpha") && Parsed.Has("beta") {
		true => Ok(()),

		false => Err(String::from("check lines did not parse back")),
	}
}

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

fn Report_Error_Line() -> Result<(), String> {
	let Line = ::Evidential::Error_Line("E1", "gate-fail", "gate", "detail");

	match Line == "error	E1	gate-fail	gate	detail" {
		true => Ok(()),

		false => Err(format!("unexpected error line `{Line}`")),
	}
}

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

fn Connective_Round_Trip() -> Result<(), String> {
	let Assembly = Connective::Node::Assembly("Gate".to_string());

	let Material = Connective::Node::Material("Check".to_string());

	let Graph = Graph_Type::Fold(
		vec![Assembly.clone(), Material.clone()],
		vec![Connective::Connection::New(
			Assembly.clone(),
			Connective::Edge::Uses,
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

fn Cell_Round_Trip() -> Result<(), String> {
	let Cell = Connective::Cell::New(
		"gate".to_string(),
		vec![Connective::Port::New(
			"in",
			Connective::Port_Direction::In,
			Connective::Port_Kind::Token,
		)],
		vec![Connective::Attribute::New("k", "v")],
		String::new(),
		String::new(),
	);

	Cell.Check()?;

	let Parsed = Connective::Cell::Parse(&Cell.Text())
		.ok_or_else(|| String::from("cell did not parse"))?;

	match Parsed == Cell && Parsed.Digest() == Cell.Digest() {
		true => Ok(()),

		false => Err(String::from("cell did not round-trip")),
	}
}

fn Activation_Round_Trip() -> Result<(), String> {
	let Activation = Connective::Activation::Activation::New(
		Connective::Activation::Cue::New(
			"gate.cell",
			Connective::Activation::Machine::Build,
		),
		Connective::Activation::Guard::New("allowed", true),
	);

	Activation.Check()?;

	let Attempt = Connective::Activation::Invocation::New(Activation);

	Attempt.Check()?;

	let Receipt = Connective::Activation::Receipt::New(
		Attempt,
		Connective::Activation::Outcome::Completed,
		"digest",
	);

	Receipt.Check()?;

	match Receipt.Passed() {
		true => Ok(()),

		false => Err(String::from("completed receipt did not pass")),
	}
}

fn Build_Round_Trip() -> Result<(), String> {
	let mut Build = Connective::Build::Build::New();

	Build
		.Watch("Cargo.toml")
		.Watch_Env("LAND")
		.Set("KEY", "VALUE")
		.Flag("alpha")
		.Value("mode", "fast")
		.Check(&Connective::Cfg::Capability_Name("gate"))
		.Warn("gate build");

	Build.Validate()?;

	let Parsed =
		Connective::Build::Build::Parse(&Build.Text()).map_err(|Why| Why)?;

	match Parsed.Text() == Build.Text() && Parsed.Digest() == Build.Digest() {
		true => Ok(()),

		false => Err(String::from("build record did not round-trip")),
	}
}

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

fn Report_Words() -> Result<(), String> {
	for Each in ::Evidential::Word::All() {
		if ::Evidential::Word::Parse(Each.Name()) != Some(Each) {
			return Err(format!("word `{}` did not round-trip", Each.Name()));
		}
	}

	::Evidential::Message::Check("gate message is a single line")?;

	::Evidential::Message::Code("Land.Maintain.Gate.Pass")?;

	::Evidential::Message::ID("gate-pass")
}

fn Pulse_Watch_Span() -> Result<(), String> {
	let One = Pulse::Span::New("gate", 1, 5);

	let Two = Pulse::Span::New("gate2", 4, 8);

	M!(Guard(
		One.Live() && One.Ticks() == 4 && One.Overlaps(&Two),
		String::from("span arithmetic is wrong")
	));

	let Entry = Pulse::Entry::New(::Evidential::Word::Note, &["gate"]);

	let Watch = Pulse::Watch {
		Word:Some(::Evidential::Word::Note),

		Contains:Some("gat".to_string()),
	};

	match Watch.Matches(&Entry) {
		true => Ok(()),

		false => Err(String::from("watch did not match entry")),
	}
}

fn Store_Digest() -> Result<(), String> {
	match Store::Model::Digest_Of("gate") == Connective::Digest_Of("gate") {
		true => Ok(()),

		false => {
			Err(String::from("store digest differs from backplane digest"))
		},
	}
}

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

fn Cfg_Round_Trip() -> Result<(), String> {
	let mut Set = Connective::Cfg::Cfg::New();

	Set.Flag("alpha").Value("mode", "fast");

	Set.Validate()?;

	let Parsed = Connective::Cfg::Cfg::Parse(&Set.Text())?;

	match Parsed == Set {
		true => Ok(()),

		false => Err(String::from("cfg did not round-trip")),
	}
}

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

fn Report_Message() -> Result<(), String> {
	::Evidential::Message::Check("gate message is a single line")?;

	::Evidential::Message::Code("Land.Maintain.Gate.Pass")?;

	::Evidential::Message::ID("gate-pass")
}

fn Pulse_Ring() -> Result<(), String> {
	let mut Ring = Pulse::Ring::New(2);

	Ring.Push(::Evidential::Word::Note, &["one"]);

	Ring.Push(::Evidential::Word::Note, &["two"]);

	Ring.Push(::Evidential::Word::Note, &["three"]);

	match Ring.Len() == 2 && Ring.Dropped_Count() == 1 {
		true => Ok(()),

		false => Err(String::from("dev ring did not bound its entries")),
	}
}

fn Factory_Manifest() -> Result<(), String> {
	let mut Manifest = Factory::Report::Manifest::New();

	Manifest.Push(Factory::Report::Record::New(
		Factory::Report::Word::Expanded,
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

fn Connective_Fold() -> Result<(), String> {
	let Graph = Graph_Type::Fold(
		vec![
			Connective::Node::Assembly("Gate".to_string()),
			Connective::Node::Material("Check".to_string()),
		],
		vec![Connective::Connection::New(
			Connective::Node::Assembly("Gate".to_string()),
			Connective::Edge::Uses,
			Connective::Node::Material("Check".to_string()),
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
