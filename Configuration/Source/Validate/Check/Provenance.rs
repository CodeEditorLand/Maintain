//! # Validate::Check::Provenance: generated-artifact provenance and digest freshness
//!
//! ## Contract
//!
//! - `Run`: call `Provenance::Check::Fn(&Root)` and report every provenance
//!   finding as an `Error` with its exact regeneration command; report one
//!   `Pass` when no finding remains. Findings carry a typed
//!   `Provenance::Check::Kind` (stale, drifted, missing, extra, unknown,
//!   invalid, metadata, header, coverage). One `Info` row reports
//!   `Provenance::Check::Coverage`: certificate-covered, gate-covered,
//!   directive-only and uncovered ledger rows.
//! - `Scan_Generated(&Root)`: scans declared generated outputs from the
//!   generation ledger (`Generator::Registry::Generators`, `Derivations`,
//!   `Other_Artifacts`), including code, Markdown, JSON certificates, TOML
//!   metadata and declared output directories walked recursively, for stale
//!   first-party source/module paths that no longer exist
//!   (`generated-stale-path`) and stale std map markers in comments/strings
//!   (`generated-stale-marker`; code tokens stay with
//!   `Validate::Check::BBTree_Adoption`). Path scanning covers files, module
//!   and directory references, and brace selectors on an existing base path.
//!   Every finding carries the owning producer's exact regeneration command
//!   from the ledger row; generated artifacts are never hand-edited.
//! - `MUST NOT` write; `Maintain Provenance` owns the manifest write and
//!   `Maintain Provenance --Check` owns the standalone exit status.
//!
//! ## Limits
//!
//! - Digest freshness proves bytes did not change since the manifest was
//!   written; each generator's own validator keeps its semantic checks.
//! - Marker/path scanning is lexical over declared generated outputs: it does
//!   not parse Rust/TypeScript/JSON/TOML and skips build-output (`Target`)
//!   paths, placeholders, globs and non-file ledger selectors. Extensionless
//!   module references count as current when the path itself or its `.rs`,
//!   `.ts` or `.tsx` sibling exists.

use ::ValidateModel::{Options, Report};

/// Run the provenance validator.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("provenance");

	match crate::Provenance::Check::Fn(&Root) {
		Err(Error) => Report.Error("read provenance", &Error),

		Ok(Findings) => {
			if Findings.is_empty() {
				Report.Pass(
					"generated artifact provenance and digests are fresh",
					"",
				);
			} else {
				for Each in &Findings {
					Report.Error(
						&format!("provenance {} [{}]", Each.ID, Each.Kind),
						&format!(
							"{}: {} (regen: {})",
							Each.Path, Each.Detail, Each.Regen
						),
					);
				}

				Report.Info(
					"regenerate the manifest after intentional changes",
					::Generator::Provenance::Contract::Regen_Command,
				);
			}
		},
	}

	match crate::Provenance::Check::Coverage(&Root) {
		Ok(Coverage) => {
			Report.Info(
				"generated artifact coverage",
				&format!(
					"{} certificate-covered, {} gate-covered, {} \
					 directive-only, {} uncovered",
					Coverage.Certificate,
					Coverage.Gate,
					Coverage.Directive,
					Coverage.Uncovered.len()
				),
			);
		},

		Err(Error) => Report.Error("read artifact coverage", &Error),
	}

	let Generated = Scan_Generated(&Root);

	if Generated.Findings.is_empty() {
		Report.Pass(
			"generated artifact markers are current",
			&format!(
				"{} declared generated output(s) scanned; 0 stale source/module paths or template markers",
				Generated.Scanned
			),
		);
	} else {
		for Each in &Generated.Findings {
			Report.Error(Each.Check, &Each.Detail);
		}
	}

	Report
}

/// One stale generated-artifact path or marker finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generated_Finding {
	/// Stable check id (`generated-stale-path` or `generated-stale-marker`).
	pub Check:&'static str,

	/// Root-relative generated output file path.
	pub Output:String,

	/// Detail including the exact regeneration command.
	pub Detail:String,
}

/// Declared generated outputs scanned for stale markers and paths.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Generated_Scan {
	/// Number of declared generated output files scanned.
	pub Scanned:usize,

	/// Findings in deterministic output/check/detail order.
	pub Findings:Vec<Generated_Finding>,
}

/// Scan declared generated outputs and output directories for stale source
/// paths and template markers.
pub fn Scan_Generated(Root:&std::path::Path) -> Generated_Scan {
	let mut Roots:bbtree::unsync::BBTreeMap<
		&'static str,
		(&'static str, &'static str),
	> = bbtree::unsync::BBTreeMap::new();

	for Row in ::Generator::Registry::Generators() {
		for &Output in Row.Outputs {
			if Is_Declared_Output_Candidate(Output) {
				Roots.entry(Output).or_insert((Row.Producer, Row.Regen));
			}
		}
	}

	for Row in ::Generator::Registry::Derivations() {
		let Ledger = &Row.Ledger;

		for &Output in Ledger.Outputs {
			if Is_Declared_Output_Candidate(Output) {
				Roots
					.entry(Output)
					.or_insert((Ledger.Producer, Ledger.Regen));
			}
		}
	}

	for Row in ::Generator::Registry::Other_Artifacts() {
		let Ledger = &Row.Ledger;

		for &Output in Ledger.Outputs {
			if Is_Declared_Output_Candidate(Output) {
				Roots
					.entry(Output)
					.or_insert((Ledger.Producer, Ledger.Regen));
			}
		}
	}

	let mut Outputs:bbtree::unsync::BBTreeMap<
		String,
		(&'static str, &'static str),
	> = bbtree::unsync::BBTreeMap::new();

	for (Output, (Producer, Regen)) in &Roots {
		let Output = *Output;
		let Producer = *Producer;
		let Regen = *Regen;
		let At = Root.join(Output.as_str());

		if At.is_dir() {
			let mut Files:Vec<String> = Vec::new();

			Collect_Output_Files(&At, Root, &mut Files);

			Files.sort();

			for File in Files {
				Outputs.entry(File).or_insert((Producer, Regen));
			}
		} else if At.is_file() && Is_Scannable_File(Output) {
			Outputs.entry(Output.to_string()).or_insert((Producer, Regen));
		}
	}

	let mut Scan = Generated_Scan::default();

	for (Output, (Producer, Regen)) in &Outputs {
		let Producer = *Producer;
		let Regen = *Regen;
		let At = Root.join(Output.as_str());

		if !At.is_file() {
			continue;
		}

		let Ok(Text) = ::ValidateModel::Repository::Read_Text(&At) else {
			continue;
		};

		Scan.Scanned += 1;

		let mut Missing:Vec<String> = Vec::new();

		for Token in First_Party_Paths(&Text) {
			if Token
				.split('/')
				.any(|Segment| Segment == "Target" || Segment == "target")
			{
				continue;
			}

			if Token.contains('<') || Token.contains('*') || Token.contains("..") {
				continue;
			}

			if !Path_Exists(Root, Token)
				&& !Missing.iter().any(|Each| Each.as_str() == Token)
			{
				Missing.push(Token.to_string());
			}
		}

		Missing.sort();

		for Token in Missing {
			Scan.Findings.push(Generated_Finding {
				Check:"generated-stale-path",

				Output:Output.clone(),

				Detail:format!(
					"{Output}: stale source path `{Token}` does not exist; regenerate with `{Regen}` (producer `{Producer}`) instead of editing the generated artifact by hand"
				),
			});
		}

		let Code_Hits = crate::Validate::Check::BBTree_Adoption::Scan_Text(&Text);

		if Code_Hits.is_empty() {
			let mut Markers:Vec<&'static str> = Vec::new();

			for &Name in crate::Validate::Check::BBTree_Adoption::Rejected {
				if Has_Word(&Text, Name) && !Markers.contains(&Name) {
					Markers.push(Name);
				}
			}

			Markers.sort();

			for Name in Markers {
				Scan.Findings.push(Generated_Finding {
					Check:"generated-stale-marker",

					Output:Output.clone(),

					Detail:format!(
						"{Output}: generated marker mentions std `{Name}`; regenerate with `{Regen}` (producer `{Producer}`) from its bbtree-emitting template instead of editing the generated artifact by hand"
					),
				});
			}
		}
	}

	Scan.Findings.sort_by(|Left, Right| {
		Left
			.Output
			.cmp(&Right.Output)
			.then(Left.Check.cmp(Right.Check))
			.then(Left.Detail.cmp(&Right.Detail))
	});

	Scan
}

/// Whether a ledger output can name a checked-in generated artifact to scan.
fn Is_Declared_Output_Candidate(Output:&str) -> bool {
	if Output.is_empty()
		|| Output.contains('#')
		|| Output.contains('*')
		|| Output.contains('<')
		|| Output.contains('{')
		|| Output.contains('}')
		|| Output.starts_with("Dependency/")
	{
		return false;
	}

	!Output
		.split('/')
		.any(|Segment| Segment == "Target" || Segment == "target")
}

/// Whether a root-relative generated file is a text artifact to scan.
fn Is_Scannable_File(Output:&str) -> bool {
	[
		".rs",
		".ts",
		".tsx",
		".md",
		".json",
		".toml",
		".css",
		".html",
		".yaml",
		".yml",
	]
	.iter()
	.any(|Suffix| Output.ends_with(*Suffix))
}

/// Collect scannable files below one declared generated output directory.
fn Collect_Output_Files(
	Directory:&std::path::Path,
	Root:&std::path::Path,
	Out:&mut Vec<String>,
) {
	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	let mut Children:Vec<std::path::PathBuf> = Entries
		.filter_map(|Each| Each.ok().map(|Entry| Entry.path()))
		.collect();

	Children.sort();

	for Child in Children {
		let Ok(Metadata) = Child.metadata() else {
			continue;
		};

		if Metadata.is_dir() {
			let Name = Child
				.file_name()
				.and_then(|Name| Name.to_str())
				.unwrap_or("");

			if Name == "Target" || Name == "target" || Name == ".git" {
				continue;
			}

			Collect_Output_Files(&Child, Root, Out);
		} else if Metadata.is_file() {
			let Ok(Relative) = Child.strip_prefix(Root) else {
				continue;
			};

			let Some(Relative) = Relative.to_str() else {
				continue;
			};

			let Relative = Relative.replace('\\', "/");

			if Is_Scannable_File(&Relative) {
				Out.push(Relative);
			}
		}
	}
}

/// Whether a first-party path or its module sibling exists.
fn Path_Exists(Root:&std::path::Path, Token:&str) -> bool {
	Root.join(Token).exists()
		|| Root.join(format!("{Token}.rs")).exists()
		|| Root.join(format!("{Token}.ts")).exists()
		|| Root.join(format!("{Token}.tsx")).exists()
}

/// First-party source/module path tokens in one generated output.
fn First_Party_Paths(Text:&str) -> Vec<&str> {
	let Bytes = Text.as_bytes();

	let Length = Bytes.len();

	let mut Out:Vec<&str> = Vec::new();

	let mut At:usize = 0;

	while At < Length {
		let mut Matched = false;

		for Prefix in ["Element/", "Substrate/", "Container/"] {
			if Bytes[At..].starts_with(Prefix.as_bytes()) {
				if At == 0 || !Is_Path_Byte(Bytes[At - 1]) {
					Matched = true;
				}

				break;
			}
		}

		if !Matched {
			At += 1;

			continue;
		}

		let Start = At;

		let mut End = At;

		while End < Length && Is_Path_Byte(Bytes[End]) {
			End += 1;
		}

		let mut Trim = End;

		while Trim > Start && matches!(Bytes[Trim - 1], b'.' | b'-' | b'/') {
			Trim -= 1;
		}

		let Token = &Text[Start..Trim];

		let Placeholder = End < Length
			&& matches!(Bytes[End], b'*' | b'<' | b'?' | b'[');

		if !Placeholder && Token.contains('/') && !Token.contains("..") {
			Out.push(Token);
		}

		At = if End > Start { End } else { Start + 1 };
	}

	Out
}

/// Whether a byte can continue a first-party path token.
fn Is_Path_Byte(Byte:u8) -> bool {
	Byte.is_ascii_alphanumeric()
		|| matches!(Byte, b'_' | b'.' | b'/' | b'-')
}

/// Whether `Text` contains `Word` as a whole identifier.
fn Has_Word(Text:&str, Word:&str) -> bool {
	let Bytes = Text.as_bytes();

	let Needle = Word.as_bytes();

	if Needle.is_empty() || Bytes.len() < Needle.len() {
		return false;
	}

	for Index in 0..=Bytes.len() - Needle.len() {
		if &Bytes[Index..Index + Needle.len()] == Needle
			&& (Index == 0 || !Is_Ident_Byte(Bytes[Index - 1]))
			&& (Index + Needle.len() == Bytes.len()
				|| !Is_Ident_Byte(Bytes[Index + Needle.len()]))
		{
			return true;
		}
	}

	false
}

/// Whether a byte can be part of an identifier.
fn Is_Ident_Byte(Byte:u8) -> bool {
	Byte.is_ascii_alphanumeric() || Byte == b'_'
}
