//! # Ownership::Check: the artifact ownership gate
//!
//! ## Contract
//!
//! - `Audit(Root, &mut Map)`: appends one `Finding` per violation:
//!   `ArtifactWithoutProducer` (generated file with no owner/producer row),
//!   `MissingArtifact` (declared checked-in output absent on disk),
//!   `InternalJSONArtifact` (internal or legacy-ratcheted JSON under an owned
//!   generated path), `WriteOutsideOwnedPath` (producer source references a
//!   generated path that is neither its declared output nor declared input) and
//!   `ConsumerReadUndeclared` (source read of an artifact by a consumer not
//!   declared for it).
//! - `Fn(Root) -> Result<(), String>`: fail with every finding rendered in
//!   deterministic order; pass when every remaining finding is accepted by the
//!   shrink-only `Ratchet` baseline, and block every new finding. Also runs the
//!   `Ownership::Size` relative size budget gate over the same derived map, so
//!   a missing baseline, unexplained size regression or invalid allowance
//!   fails the ownership gate and `Ownership --Check`.
//! - `Findings(Root) -> Result<Vec<Finding>, String>`: the typed finding list
//!   from the typed generation-ledger view (`Registry::Ledger::Fn()`).
//! - `Findings_From(Root, &Ledger)`: the typed finding list over an explicit
//!   ledger view.
//! - `Blocking(Root) -> Result<Vec<Finding>, String>`: findings outside the
//!   legacy ratchet; only these fail the gate.
//! - `Validate(Options) -> Report`: adapter for `Validate::Registry::All`;
//!   appends the `Ownership::Size` validator rows (baseline/findings/shrink/pass).
//! - `Fn_From`, `Blocking_From` and `Validate_From`: the ownership-only seams
//!   over an explicit ledger view used by fixture tests; public `Fn`/`Validate`
//!   add the size budget gate.
//! - `MUST` never stop at the first finding and never write.
//!
//! ## Limits
//!
//! - Source reference scanning is lexical (non-comment quoted string literals
//!   under generated roots); it is a declaration-drift gate, not a semantic
//!   proof of what a generator writes at runtime.
//! - A source-relative literal is resolved against the producer source's
//!   directory and the producer host Element root before comparison, so a
//!   `#[path = "../Generated/Foo.rs"]` read is covered by the declared
//!   `Element/<Owner>/.../Generated/Foo.rs` row without hand-copied aliases,
//!   while a literal resolving to an undeclared path still fails.

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

/// Append every ownership finding to the map.
pub fn Audit(Root:&Path, Map:&mut super::Model::Map) {
	let mut Findings:Vec<super::Model::Finding> = Vec::new();

	for Row in &Map.Artifacts {
		if !Row.Declared || Row.Producer.is_empty() || Row.Owner.is_empty() {
			Findings.push(super::Model::Finding {
				Kind:super::Contract::Finding_Artifact_Without_Producer
					.to_string(),
				Path:Row.Path.clone(),
				Producer:Row.Producer.clone(),
				Consumer:String::new(),
				Detail:String::from(
					"generated artifact has no producer row in the generation \
					 ledger; declare its producer and outputs or delete the \
					 mirror",
				),
			});
		}

		if Row.Kind == "Missing" {
			Findings.push(super::Model::Finding {
				Kind:super::Contract::Finding_Missing_Artifact.to_string(),
				Path:Row.Path.clone(),
				Producer:Row.Producer.clone(),
				Consumer:String::new(),
				Detail:format!(
					"declared checked-in output is missing; regenerate with \
					 `{}`",
					Map.Producers
						.iter()
						.find(|Each| Each.ID == Row.Producer)
						.map(|Each| Each.Regen.as_str())
						.unwrap_or("the owning producer")
				),
			});
		}

		if Row.Format == "InternalJSON" || Row.Format == "LegacyJSON" {
			let Detail = if Row.Format == "LegacyJSON" {
				"legacy internal JSON artifact; migrate to redb rows \
				 (LibraryStore::Derived) or a typed Rust/TS projection and \
				 delete the JSON writer, reader and file together"
			} else {
				"new internal JSON artifact is not allowed; publish rows \
				 through LibraryStore::Derived or emit a typed Rust/TS \
				 projection"
			};

			Findings.push(super::Model::Finding {
				Kind:super::Contract::Finding_Internal_JSON.to_string(),
				Path:Row.Path.clone(),
				Producer:Row.Producer.clone(),
				Consumer:String::new(),
				Detail:Detail.to_string(),
			});
		}
	}

	for Producer in &Map.Producers {
		let At = Root.join(&Producer.Source);

		let Ok(Text) = std::fs::read_to_string(&At) else {
			continue;
		};

		let mut Reported:BTreeSet<String> = BTreeSet::new();

		for Line in Text.lines() {
			let Trimmed = Line.trim();

			if Trimmed.starts_with("//")
				|| Trimmed.starts_with('*')
				|| Trimmed.starts_with("/*")
			{
				continue;
			}

			for Literal in Quoted_Literals(Line) {
				if Literal.chars().any(char::is_whitespace) {
					continue;
				}

				if !Literal.contains("Generated/")
					&& !Literal.contains(".config/land/generated")
				{
					continue;
				}

				if Output_Covers(&Producer.Outputs, &Literal)
					|| Input_Covers(&Producer.Inputs, &Literal)
					|| Literal_Candidates(&Literal, &Producer.Source)
						.iter()
						.any(|Candidate| {
							Output_Covers(&Producer.Outputs, Candidate)
								|| Input_Covers(&Producer.Inputs, Candidate)
						}) {
					continue;
				}

				if !Reported.insert(Literal.clone()) {
					continue;
				}

				Findings.push(super::Model::Finding {
					Kind:super::Contract::Finding_Write_Outside_Owned_Path
						.to_string(),
					Path:Literal.clone(),
					Producer:Producer.ID.clone(),
					Consumer:String::new(),
					Detail:format!(
						"{} references generated path `{Literal}` that is \
						 neither a declared output nor a declared input; add \
						 the owned output or declared input to the ledger or \
						 stop writing outside the owned paths",
						Producer.Source
					),
				});
			}
		}
	}

	for (Artifact, Consumer, File, Line) in Read_Edges(Root, Map) {
		let Some(Row) = Map.Artifacts.iter().find(|Each| Each.Path == Artifact)
		else {
			continue;
		};

		if Row.Consumers.iter().any(|Each| Each == &Consumer) {
			continue;
		}

		Findings.push(super::Model::Finding {
			Kind:super::Contract::Finding_Consumer_Read_Undeclared.to_string(),
			Path:Artifact.clone(),
			Producer:Row.Producer.clone(),
			Consumer:Consumer.clone(),
			Detail:format!(
				"{File}:{Line}: consumer `{Consumer}` reads an artifact not \
				 declared for it; add the artifact to a `{Consumer}` \
				 producer's Inputs or remove the read"
			),
		});
	}

	Findings.sort();

	Findings.dedup();

	Map.Findings = Findings;
}

/// Return the ownership findings for one root.
pub fn Findings(Root:&Path) -> Result<Vec<super::Model::Finding>, String> {
	Findings_From(Root, &crate::Registry::Ledger::Fn())
}

/// Return the ownership findings for one root over an explicit ledger view.
pub fn Findings_From(
	Root:&Path,

	Ledger:&crate::Registry::Ledger::Struct,
) -> Result<Vec<super::Model::Finding>, String> {
	let Map = super::Collect::Build_From(Root, Ledger)?;

	Ok(Map.Findings)
}

/// Return every ownership finding outside the accepted legacy ratchet.
pub fn Blocking(Root:&Path) -> Result<Vec<super::Model::Finding>, String> {
	Blocking_From(Root, &crate::Registry::Ledger::Fn())
}

/// Return every ownership finding outside the accepted legacy ratchet over an
/// explicit ledger view.
pub fn Blocking_From(
	Root:&Path,

	Ledger:&crate::Registry::Ledger::Struct,
) -> Result<Vec<super::Model::Finding>, String> {
	Ok(Findings_From(Root, Ledger)?
		.into_iter()
		.filter(|Each| !super::Ratchet::Accepts_Finding(Each))
		.collect())
}

/// Fail with every new ownership finding and every size budget failure;
/// accepted legacy findings stay visible in `Findings`/`Validate` as
/// ratcheted warnings.
pub fn Fn(Root:&Path) -> Result<(), String> {
	let Ledger = crate::Registry::Ledger::Fn();

	let Map = super::Collect::Build_From(Root, &Ledger)?;

	let Ownership = Ownership_Failure(&Blocking_Of(&Map));

	let Size = super::Size::Check::Fn_From_Map(Root, &Map);

	match (Ownership, Size) {
		(Ok(()), Ok(())) => Ok(()),

		(Err(Why), Ok(())) | (Ok(()), Err(Why)) => Err(Why),

		(Err(Left), Err(Right)) => Err(format!("{Left}\n{Right}")),
	}
}

/// Fail with every new ownership finding over an explicit ledger view.
pub fn Fn_From(
	Root:&Path,

	Ledger:&crate::Registry::Ledger::Struct,
) -> Result<(), String> {
	let Map = super::Collect::Build_From(Root, Ledger)?;

	Ownership_Failure(&Blocking_Of(&Map))
}

/// Run the ownership and size budget validators and map every failure to a
/// report error.
pub fn Validate(
	Options:&crate::Validate::Options::Struct,
) -> crate::Validate::Report::Report {
	let Ledger = crate::Registry::Ledger::Fn();

	let Root = Options.Root_Path();

	let mut Report = crate::Validate::Report::Report::New("ownership");

	match super::Collect::Build_From(&Root, &Ledger) {
		Err(Error) => Report.Error("build ownership map", &Error),

		Ok(Map) => {
			Append_Ownership_Validation(&mut Report, &Map);

			match super::Size::Collect::Report_From_Map(&Root, &Map) {
				Err(Error) => {
					Report.Error("measure artifact sizes", &Error)
				},

				Ok(Size) => {
					super::Size::Check::Append_Validation(&mut Report, &Size)
				},
			}
		},
	}

	Report
}

/// Run the ownership validator over an explicit ledger view.
pub fn Validate_From(
	Options:&crate::Validate::Options::Struct,

	Ledger:&crate::Registry::Ledger::Struct,
) -> crate::Validate::Report::Report {
	let Root = Options.Root_Path();

	let mut Report = crate::Validate::Report::Report::New("ownership");

	match super::Collect::Build_From(&Root, Ledger) {
		Err(Error) => Report.Error("build ownership map", &Error),

		Ok(Map) => Append_Ownership_Validation(&mut Report, &Map),
	}

	Report
}

fn Blocking_Of(Map:&super::Model::Map) -> Vec<super::Model::Finding> {
	Map.Findings
		.iter()
		.filter(|Each| !super::Ratchet::Accepts_Finding(*Each))
		.cloned()
		.collect()
}

fn Ownership_Failure(Findings:&[super::Model::Finding]) -> Result<(), String> {
	if Findings.is_empty() {
		return Ok(());
	}

	let Lines:Vec<String> = Findings
		.iter()
		.map(|Each| {
			format!(
				"[{}] {} (producer={}, consumer={}): {}",
				Each.Kind, Each.Path, Each.Producer, Each.Consumer, Each.Detail
			)
		})
		.collect();

	Err(Lines.join("\n"))
}

fn Append_Ownership_Validation(
	Report:&mut crate::Validate::Report::Report,

	Map:&super::Model::Map,
) {
	let Blocking:Vec<&super::Model::Finding> = Map
		.Findings
		.iter()
		.filter(|Each| !super::Ratchet::Accepts_Finding(*Each))
		.collect();

	let Ratcheted = Map.Findings.len() - Blocking.len();

	for Finding in &Map.Findings {
		if super::Ratchet::Accepts_Finding(Finding) {
			Report.Warn(
				&format!(
					"ownership {} [{}] (ratcheted legacy)",
					Finding.Path, Finding.Kind
				),
				&format!(
					"producer={} consumer={}: {}",
					Finding.Producer, Finding.Consumer, Finding.Detail
				),
			);
		}
	}

	if Blocking.is_empty() {
		Report.Pass(
			"every new generated artifact has an owner/producer and \
			 declared consumers; legacy findings are ratcheted",
			&format!(
				"artifacts={} producers={} checked-in={} build-only={} \
				 runtime-redb={} ratcheted-findings={Ratcheted}",
				Map.Artifacts.len(),
				Map.Producers.len(),
				Map.Storage_Count(super::Contract::Storage_CheckedIn),
				Map.Storage_Count(super::Contract::Storage_BuildOnly),
				Map.Storage_Count(super::Contract::Storage_RuntimeRedb),
			),
		);
	} else {
		for Finding in &Blocking {
			let Finding = *Finding;

			Report.Error(
				&format!("ownership {} [{}]", Finding.Path, Finding.Kind),
				&format!(
					"producer={} consumer={}: {}",
					Finding.Producer, Finding.Consumer, Finding.Detail
				),
			);
		}

		Report.Info(
			"regenerate the ownership map after intentional changes",
			super::Contract::Regen_Command,
		);
	}
}

fn Output_Covers(Outputs:&[String], Literal:&str) -> bool {
	for Raw in Outputs {
		let Output = Raw
			.split('#')
			.next()
			.unwrap_or(Raw.as_str())
			.trim()
			.trim_end_matches('/');

		if Output.is_empty() {
			continue;
		}

		if Literal == Output
			|| Literal.starts_with(&format!("{Output}/"))
			|| Output.starts_with(&format!("{Literal}/"))
			|| Literal.contains(Output)
		{
			return true;
		}
	}

	false
}

fn Input_Covers(Inputs:&[String], Literal:&str) -> bool {
	for Raw in Inputs {
		let Input = Raw.trim();

		if Input.is_empty() {
			continue;
		}

		if Input == Literal
			|| super::Collect::Input_Matches(Input, Literal)
			|| Input.contains(Literal)
			|| Literal.contains(Input)
		{
			return true;
		}
	}

	false
}

/// Root-relative candidates for one literal found in a producer source:
/// root paths stay as written; source-relative paths resolve against the
/// source directory and against the host Element root (build scripts write
/// Element-root-relative constants).
fn Literal_Candidates(Literal:&str, Source:&str) -> Vec<String> {
	let Literal = Literal.replace('\\', "/");

	if Literal.starts_with("Element/")
		|| Literal.starts_with(".config/")
		|| Literal.starts_with("Target/")
	{
		return vec![Normalize(&Literal)];
	}

	let Host = super::Contract::Host(Source);

	if let Some(Rest) = Literal.strip_prefix('/') {
		return vec![Normalize(&format!("Element/{Host}/{Rest}"))];
	}

	let Directory = Source.rsplit_once('/').map(|(Each, _)| Each).unwrap_or("");

	vec![
		Normalize(&format!("{Directory}/{Literal}")),
		Normalize(&format!("Element/{Host}/{Literal}")),
	]
}

/// Every non-comment quoted string literal on one line.
fn Quoted_Literals(Line:&str) -> Vec<String> {
	let Chars:Vec<char> = Line.chars().collect();

	let mut Out:Vec<String> = Vec::new();

	let mut Index = 0usize;

	while Index < Chars.len() {
		let Current = Chars[Index];

		if Current != '"' && Current != '\'' && Current != '`' {
			Index += 1;

			continue;
		}

		Index += 1;

		let mut Literal = String::new();

		let mut Closed = false;

		while Index < Chars.len() {
			let Each = Chars[Index];

			if Each == '\\' && Index + 1 < Chars.len() {
				Literal.push(Chars[Index + 1]);

				Index += 2;

				continue;
			}

			if Each == Current {
				Closed = true;

				Index += 1;

				break;
			}

			Literal.push(Each);

			Index += 1;
		}

		if Closed {
			Out.push(Literal);
		}
	}

	Out
}

fn Normalize(Path:&str) -> String {
	let mut Stack:Vec<&str> = Vec::new();

	for Segment in Path.split('/') {
		match Segment {
			"" | "." => {},

			".." => {
				Stack.pop();
			},

			Other => Stack.push(Other),
		}
	}

	Stack.join("/")
}

fn Resolve_Literal(Literal:&str, File:&str, Host:&str) -> Option<String> {
	let Literal = Literal.replace('\\', "/");

	if !Literal.contains("Generated/") {
		return None;
	}

	if Literal.starts_with("Element/")
		|| Literal.starts_with(".config/")
		|| Literal.starts_with("Target/")
	{
		return Some(Normalize(&Literal));
	}

	if let Some(Rest) = Literal.strip_prefix('/') {
		return Some(Normalize(&format!("Element/{Host}/{Rest}")));
	}

	let Directory = File.rsplit_once('/').map(|(Each, _)| Each).unwrap_or("");

	Some(Normalize(&format!("{Directory}/{Literal}")))
}

fn Match_Artifacts(Map:&super::Model::Map, Candidate:&str) -> Vec<String> {
	let Exact:Vec<String> = Map
		.Artifacts
		.iter()
		.filter(|Each| Each.Path == Candidate)
		.map(|Each| Each.Path.clone())
		.collect();

	if !Exact.is_empty() {
		return Exact;
	}

	let Prefix = format!("{}/", Candidate.trim_end_matches('/'));

	Map.Artifacts
		.iter()
		.filter(|Each| Each.Path.starts_with(&Prefix))
		.map(|Each| Each.Path.clone())
		.collect()
}

fn Collect_Sources(Root:&Path) -> Vec<PathBuf> {
	let mut Files:Vec<PathBuf> = Vec::new();

	let Ok(Elements) = std::fs::read_dir(Root.join("Element")) else {
		return Files;
	};

	for Element in Elements.flatten() {
		let Ok(File_Type) = Element.file_type() else {
			continue;
		};

		if !File_Type.is_dir() {
			continue;
		}

		let Base = Element.path();

		for Sub in [
			"Configuration/Source",
			"Source",
			"Lower/Configuration/Source",
			"Binary",
			"Configuration/Build",
		] {
			Walk_Sources(&Base.join(Sub), &mut Files);
		}
	}

	Files
}

fn Walk_Sources(Directory:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Ok(File_Type) = Entry.file_type() else {
			continue;
		};

		if File_Type.is_dir() {
			if matches!(
				Entry.file_name().to_string_lossy().as_ref(),
				"Generated"
					| "Test"
					| "Tests"
					| "Documentation"
					| "Target"
					| "node_modules"
					| ".git"
			) {
				continue;
			}

			Walk_Sources(&Path, Out);

			continue;
		}

		if !File_Type.is_file() {
			continue;
		}

		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		if (Name.ends_with(".rs")
			|| Name.ends_with(".ts")
			|| Name.ends_with(".tsx")
			|| Name.ends_with(".mts")
			|| Name.ends_with(".cts"))
				&& !(Name.ends_with("Tests.rs")
					|| Name.ends_with("Test.rs")
					|| Name.contains(".test.")
					|| Name.ends_with(".spec.ts"))
		{
			Out.push(Path);
		}
	}
}

/// Whether one source line is a read construct (include/path/import/require),
/// not a registry row or metadata table that merely names artifact paths.
fn Is_Read_Line(Line:&str) -> bool {
	let Trimmed = Line.trim_start();

	Line.contains("include!")
		|| Line.contains("include_str!")
		|| Line.contains("include_bytes!")
		|| Line.contains("#[path")
		|| Line.contains(" from ")
		|| Trimmed.starts_with("from ")
		|| Line.contains("import ")
		|| Line.contains("require(")
		|| (Line.contains("export ") && Line.contains(" from "))
}

/// Every undeclared consumer read edge: `(artifact, consumer, file, line)`.
fn Read_Edges(
	Root:&Path,

	Map:&super::Model::Map,
) -> Vec<(String, String, String, usize)> {
	let mut Edges:BTreeSet<(String, String)> = BTreeSet::new();

	let mut Out:Vec<(String, String, String, usize)> = Vec::new();

	for File in Collect_Sources(Root) {
		let Ok(Text) = std::fs::read_to_string(&File) else {
			continue;
		};

		if !Text.contains("Generated/") {
			continue;
		}

		let Relative = super::Collect::Relative_Path(Root, &File);

		let Host = super::Contract::Host(&Relative);

		for (Index, Line) in Text.lines().enumerate() {
			let Trimmed = Line.trim();

			if Trimmed.starts_with("//")
				|| Trimmed.starts_with('*')
				|| Trimmed.starts_with("/*")
			{
				continue;
			}

			if !Is_Read_Line(Line) {
				continue;
			}

			for Literal in Quoted_Literals(Line) {
				let Some(Candidate) =
					Resolve_Literal(&Literal, &Relative, &Host)
				else {
					continue;
				};

				let mut Matched = Match_Artifacts(Map, &Candidate);

				if Matched.is_empty() {
					if let Some(Stem) = Candidate.strip_suffix(".js") {
						Matched = Match_Artifacts(Map, &format!("{Stem}.ts"));
					}
				}

				for Artifact in Matched {
					if !Edges.insert((Artifact.clone(), Host.clone())) {
						continue;
					}

					Out.push((
						Artifact,
						Host.clone(),
						Relative.clone(),
						Index + 1,
					));
				}
			}
		}
	}

	Out
}
