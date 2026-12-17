//! # Gate: re-runnable checks over the shared models
//!
//! ## What this is
//!
//! A small set of validation gates that can be run from the CLI without
//! touching the filesystem: the Materia catalogue shape, Maintain's own
//! assembly declaration and graph, and a Backplane round-trip smoke check.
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

use Backplane::Backplane as Graph_Type;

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

	Out.push(Outcome::New("Catalogue", Materia::Catalogue::Validate()));

	Out.push(Outcome::New(
		"CatalogueCount",
		match Materia::Catalogue::Count() == 48 {
			true => Ok(()),

			false => {
				Err(format!(
					"catalogue has {} addresses, expected 48",
					Materia::Catalogue::Count()
				))
			},
		},
	));

	Out.push(Outcome::New(
		"AssemblyDeclaration",
		Assembly::Declaration().Check(),
	));

	Out.push(Outcome::New("AssemblyGraph", Assembly::Graph().map(|_| ())));

	Out.push(Outcome::New("BackplaneFold", Backplane_Fold()));

	Out.push(Outcome::New("FactoryManifest", Factory_Manifest()));

	Out.push(Outcome::New("CfgRoundTrip", Cfg_Round_Trip()));

	Out.push(Outcome::New("ProviderQualified", Provider_Qualified()));

	Out.push(Outcome::New("ReportMessage", Report_Message()));

	Out.push(Outcome::New("DevRing", Dev_Ring()));

	Out.push(Outcome::New("ErrorDeclarations", Error_Declarations()));

	Out.push(Outcome::New("BackplaneRoundTrip", Backplane_Round_Trip()));

	Out.push(Outcome::New("CellRoundTrip", Cell_Round_Trip()));

	Out.push(Outcome::New("ActivationRoundTrip", Activation_Round_Trip()));

	Out.push(Outcome::New("BuildRoundTrip", Build_Round_Trip()));

	Out.push(Outcome::New("MateriaPure", Materia_Pure()));

	Out.push(Outcome::New("ReportWords", Report_Words()));

	Out.push(Outcome::New("DevWatchSpan", Dev_Watch_Span()));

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

	let Tables = Factory::Local::Fn(Source)?;

	match Tables.len() == 1 {
		true => Ok(()),

		false => Err(format!("expected one local table, got {}", Tables.len())),
	}
}

fn Store_Emit() -> Result<(), String> {
	match Store::Emit::Cfg_Flags_From(&[], &[]).is_empty() {
		true => Ok(()),

		false => Err(String::from("empty cfg inputs produced output")),
	}
}

fn Cfg_Check_Lines() -> Result<(), String> {
	let mut Set = Backplane::Cfg::Cfg::New();

	Set.Flag("alpha").Flag("beta");

	let Parsed = Backplane::Cfg::Cfg::Parse_Check(&Set.Check_Text())?;

	match Parsed.Len() == 2 && Parsed.Has("alpha") && Parsed.Has("beta") {
		true => Ok(()),

		false => Err(String::from("check lines did not parse back")),
	}
}

fn Assembly_Round_Trip() -> Result<(), String> {
	let Declaration = Assembly::Declaration();

	let Text = Declaration.Normalise().Text();

	let Parsed = Materia::Assembly::Parse(&Text)
		.ok_or_else(|| String::from("assembly text did not parse"))?;

	match Parsed == Declaration.Normalise()
		&& Parsed.Digest() == Declaration.Digest()
	{
		true => Ok(()),

		false => Err(String::from("assembly declaration did not round-trip")),
	}
}

fn Report_Error_Line() -> Result<(), String> {
	let Line = ::Report::Error_Line("E1", "gate-fail", "gate", "detail");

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

fn Backplane_Round_Trip() -> Result<(), String> {
	let Assembly = Backplane::Node::Assembly("Gate".to_string());

	let Material = Backplane::Node::Material("Check".to_string());

	let Graph = Graph_Type::Fold(
		vec![Assembly.clone(), Material.clone()],
		vec![Backplane::Connection::New(
			Assembly.clone(),
			Backplane::Edge::Uses,
			Material.clone(),
		)],
	)
	.map_err(|Why| Why.Text())?;

	Graph.Validate()?;

	let Parsed = Graph_Type::Parse(&Graph.Text()).map_err(|Why| Why.Text())?;

	if !Parsed.Check_Digest() {
		return Err(String::from("parsed graph digest does not match"));
	}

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
	let Cell = Backplane::Cell::New(
		"gate".to_string(),
		vec![Backplane::Port::New(
			"in",
			Backplane::Port_Direction::In,
			Backplane::Port_Kind::Token,
		)],
		vec![Backplane::Attribute::New("k", "v")],
		String::new(),
		String::new(),
	);

	Cell.Check()?;

	let Parsed = Backplane::Cell::Parse(&Cell.Text())
		.ok_or_else(|| String::from("cell did not parse"))?;

	match Parsed == Cell && Parsed.Digest() == Cell.Digest() {
		true => Ok(()),

		false => Err(String::from("cell did not round-trip")),
	}
}

fn Activation_Round_Trip() -> Result<(), String> {
	let Activation = Backplane::Activation::Activation::New(
		Backplane::Activation::Cue::New(
			"gate.cell",
			Backplane::Activation::Machine::Build,
		),
		Backplane::Activation::Guard::New("allowed", true),
	);

	Activation.Check()?;

	let Attempt = Backplane::Activation::Invocation::New(Activation);

	Attempt.Check()?;

	let Receipt = Backplane::Activation::Receipt::New(
		Attempt,
		Backplane::Activation::Outcome::Completed,
		"digest",
	);

	Receipt.Check()?;

	match Receipt.Passed() {
		true => Ok(()),

		false => Err(String::from("completed receipt did not pass")),
	}
}

fn Build_Round_Trip() -> Result<(), String> {
	let mut Build = Backplane::Build::Build::New();

	Build
		.Watch("Cargo.toml")
		.Watch_Env("LAND")
		.Set("KEY", "VALUE")
		.Flag("alpha")
		.Value("mode", "fast")
		.Check(&Backplane::Cfg::Capability_Name("gate"))
		.Warn("gate build");

	Build.Validate()?;

	let Parsed =
		Backplane::Build::Build::Parse(&Build.Text()).map_err(|Why| Why)?;

	match Parsed.Text() == Build.Text() && Parsed.Digest() == Build.Digest() {
		true => Ok(()),

		false => Err(String::from("build record did not round-trip")),
	}
}

fn Materia_Pure() -> Result<(), String> {
	let Coordinate = Materia::Coordinate::Coordinate::Parse("Core/Seal");

	Coordinate.Validate()?;

	if Coordinate.Join("Gate").Text() != "Core/Seal/Gate" {
		return Err(String::from("coordinate join is wrong"));
	}

	if Materia::Delta::Delta::Added(1).Reverse()
		!= Materia::Delta::Delta::Removed(1)
	{
		return Err(String::from("delta reverse is wrong"));
	}

	let Digest = Materia::Seal::Digest_Of("gate");

	if !Materia::Seal::Verify("gate", &Digest) {
		return Err(String::from("seal verify failed"));
	}

	if Materia::Level::Level::Materia.Depth() != 0 {
		return Err(String::from("level depth is wrong"));
	}

	Ok(())
}

fn Report_Words() -> Result<(), String> {
	for Each in ::Report::Word::All() {
		if ::Report::Word::Parse(Each.Name()) != Some(Each) {
			return Err(format!("word `{}` did not round-trip", Each.Name()));
		}
	}

	::Report::Message::Check("gate message is a single line")?;

	::Report::Message::Code("Land.Maintain.Gate.Pass")?;

	::Report::Message::ID("gate-pass")
}

fn Dev_Watch_Span() -> Result<(), String> {
	let One = Dev::Span::New("gate", 1, 5);

	let Two = Dev::Span::New("gate2", 4, 8);

	if !One.Live() || One.Ticks() != 4 || !One.Overlaps(&Two) {
		return Err(String::from("span arithmetic is wrong"));
	}

	let Entry = Dev::Entry::New(::Report::Word::Note, &["gate"]);

	let Watch = Dev::Watch {
		Word:Some(::Report::Word::Note),

		Contains:Some("gat".to_string()),
	};

	match Watch.Matches(&Entry) {
		true => Ok(()),

		false => Err(String::from("watch did not match entry")),
	}
}

fn Store_Digest() -> Result<(), String> {
	match Store::Model::Digest_Of("gate") == Backplane::Digest_Of("gate") {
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
	let mut Set = Backplane::Cfg::Cfg::New();

	Set.Flag("alpha").Value("mode", "fast");

	Set.Validate()?;

	let Parsed = Backplane::Cfg::Cfg::Parse(&Set.Text())?;

	match Parsed == Set {
		true => Ok(()),

		false => Err(String::from("cfg did not round-trip")),
	}
}

fn Provider_Qualified() -> Result<(), String> {
	let Qualification =
		Materia::Qualification::New("Notation/Seal", "gate:receipt");

	Qualification.Check()?;

	let Provider = Materia::Provider::New(
		"GateProvider",
		"Notation/Seal",
		"Maintain::Gate",
		Qualification,
	);

	Provider.Check()?;

	Materia::Providers_Qualified(&[Provider])
}

fn Report_Message() -> Result<(), String> {
	::Report::Message::Check("gate message is a single line")?;

	::Report::Message::Code("Land.Maintain.Gate.Pass")?;

	::Report::Message::ID("gate-pass")
}

fn Dev_Ring() -> Result<(), String> {
	let mut Ring = Dev::Ring::New(2);

	Ring.Push(::Report::Word::Note, &["one"]);

	Ring.Push(::Report::Word::Note, &["two"]);

	Ring.Push(::Report::Word::Note, &["three"]);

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

fn Backplane_Fold() -> Result<(), String> {
	let Graph = Graph_Type::Fold(
		vec![
			Backplane::Node::Assembly("Gate".to_string()),
			Backplane::Node::Material("Check".to_string()),
		],
		vec![Backplane::Connection::New(
			Backplane::Node::Assembly("Gate".to_string()),
			Backplane::Edge::Uses,
			Backplane::Node::Material("Check".to_string()),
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
