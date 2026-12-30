//! # Validate::Check::Doc_Links: generated documentation paths resolve to owned artifacts
//!
//! ## Contract
//!
//! - Authored Markdown documents (READMEs, `Documentation/**`, Element and
//!   Substrate docs) MUST NOT reference a generated artifact path that neither
//!   exists on disk nor is declared by the generation ledger
//!   (`Registry::Generators`, `Registry::Derivations`,
//!   `Registry::Other_Artifacts`).
//! - Two reference forms are checked:
//!   - inline code spans (backticks) containing `Generated/` or
//!     `.config/land/generated`;
//!   - Markdown link targets (`](...)`) containing the same generated markers.
//! - A reference is resolved as:
//!   - root-relative when it starts with `Element/`, `Substrate/`,
//!     `Documentation/` or `.config/`;
//!   - Element-relative when the document lives under `Element/<Owner>/`;
//!   - `Element/<reference>` and `Element/<Name>/<reference>` for every
//!     workspace Element (authored shorthand such as
//!     `Configuration/Generated/Surface/`);
//!   - document-directory-relative.
//! - A resolved candidate is valid when it exists on disk (file or directory)
//!   or is a declared ledger input/output (or a directory prefix of one).
//! - `MUST` report every broken reference with document, line and token, not
//!   stop at the first.
//! - `MUST` skip historical changelogs, upstream fact tables (`Model/`),
//!   generated rustdoc (`Documentation/Rust/`), build outputs (`Target/`),
//!   package specifiers (`@scope/...`), upstream `vs/` paths and tokens with
//!   template placeholders (`<...>`, `*`, `{...}`).
//! - `MUST` be read-only: it never writes or regenerates documentation.
//!
//! ## Limits
//!
//! - Lexical Markdown scan, not a Markdown AST: fenced code blocks are scanned
//!   like prose, and only backticked spans and `](...)` link targets are
//!   considered; bare prose paths are not.
//! - Build-only `Target/...` outputs and generated rustdoc are outside the
//!   check; existence of an artifact is proved, not its freshness (the
//!   `ownership` and `provenance` validators own that).

/// Directory names never descended into while scanning authored Markdown.
const Ignore_Directories:&[&str] = &[
	"Target",
	"target",
	"node_modules",
	".git",
	".notes",
	"Dependency",
	"dist",
	".pnpm-store",
	".turbo",
	".astro",
	"coverage",
	"vendor",
	"vendored",
	"third_party",
];

/// File names whose generated references are historical, not current docs.
const Ignored_Files:&[&str] =
	&["CHANGELOG.md", "CODE_OF_CONDUCT.md", "SECURITY.md", "CONTRIBUTING.md"];

/// Runs the generated documentation link validation check.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("doc-links");

	let Walk_Options = Walk_Options {
		Extensions:Some(&[".md"]),

		Ignore_Directories,

		Ignore_File:None,

		Max_Bytes:None,
	};

	let mut Candidates:Vec<(String, std::path::PathBuf)> = Vec::new();

	for File in Walk(&Root, &Walk_Options) {
		let Relative = Relative_To(&Root, &File);

		if !Is_Authored_Document(&Relative) {
			continue;
		}

		Candidates.push((Relative, File));
	}

	// Each authored document's generated-reference scan is independent; scan
	// concurrently on the shared Maintain pool and fold in walk order below so
	// reference totals and broken-link rows keep the sequential order.
	let Scans:Vec<Option<(usize, Vec<String>)>> =
		::Runtime::Pool::Ordered::Fn::Fn(&Candidates, |(Relative, File)| {
			let Scan = match std::fs::read_to_string(File) {
				Ok(Text) => Some(Scan_Document(&Root, Relative, &Text)),

				Err(_) => None,
			};

			Ok::<_, ::Generator::Runtime::Error::Enum>(Scan)
		})
		.unwrap_or_else(|_| {
			Candidates
				.iter()
				.map(|(Relative, File)| match std::fs::read_to_string(File) {
					Ok(Text) => Some(Scan_Document(&Root, Relative, &Text)),

					Err(_) => None,
				})
				.collect()
		});

	let mut Documents = 0usize;

	let mut References = 0usize;

	let mut Broken:Vec<String> = Vec::new();

	for Scan in Scans {
		let Some((Count, Problems)) = Scan else {
			continue;
		};

		Documents += 1;

		References += Count;

		Broken.extend(Problems);
	}
	if Broken.is_empty() {
		Out.Pass(
			"generated-doc-links",

			&format!(
				"{Documents} authored Markdown document(s) scanned; {References} generated path reference(s) resolve to existing or declared artifacts"
			),
		);
	} else {
		for Each in &Broken {
			Out.Error("generated-doc-links", Each);
		}
	}

	Out
}

/// Whether one Markdown file is an authored current document.
/// Scan one authored document for generated-path references and broken links.
fn Scan_Document(
	Root:&std::path::Path,
	Relative:&str,
	Text:&str,
) -> (usize, Vec<String>) {
	let mut References = 0usize;

	let mut Broken:Vec<String> = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Line_Number = Index + 1;

		for Token in Backticked_Tokens(Line) {
			let Clean = Clean_Token(&Token);

			if !Is_Generated_Reference(&Clean) {
				continue;
			}

			if Clean.starts_with("Target/") {
				continue;
			}

			References += 1;

			if !Resolves(Root, &Clean, Relative) {
				Broken.push(format!(
					"{Relative}:{Line_Number}: `{Clean}` resolves to no existing or declared generated artifact"
				));
			}
		}

		for Target in Link_Targets(Line) {
			let Clean = Clean_Token(&Target);

			if !Is_Generated_Reference(&Clean)
				|| Clean.starts_with("Target/")
			{
				continue;
			}

			References += 1;

			let Candidate = if let Some(Rest) = Clean.strip_prefix('/') {
				Normalize(Rest)
			} else {
				let Directory = Relative
					.rsplit_once('/')
					.map(|(Each, _)| Each)
					.unwrap_or("");

				Normalize(&format!("{Directory}/{Clean}"))
			};

			if !Exists(Root, &Candidate) && !Is_Declared(&Candidate) {
				Broken.push(format!(
					"{Relative}:{Line_Number}: link `{Clean}` resolves to `{Candidate}`, which is not an existing or declared generated artifact"
				));
			}
		}
	}

	(References, Broken)
}

fn Is_Authored_Document(Relative:&str) -> bool {
	let Name = Relative.rsplit('/').next().unwrap_or(Relative);

	if Ignored_Files.iter().any(|Each| *Each == Name) {
		return false;
	}

	if Relative.contains("/Documentation/Rust/") {
		return false;
	}

	if Relative.contains("/Model/") {
		return false;
	}

	true
}

/// Clean one candidate token: strip fragments and trailing prose punctuation.
fn Clean_Token(Token:&str) -> String {
	Token
		.split('#')
		.next()
		.unwrap_or(Token)
		.trim()
		.trim_end_matches(|Character| {
			matches!(Character, ')' | ',' | '.' | ';' | ':')
		})
		.to_string()
}

/// Whether one token names a generated path worth validating.
fn Is_Generated_Reference(Token:&str) -> bool {
	if Token.is_empty()
		|| Token.contains(' ')
		|| Token.contains('<')
		|| Token.contains('>')
		|| Token.contains('*')
		|| Token.contains('{')
		|| Token.contains('}')
		|| Token.contains('|')
		|| Token.contains('(')
		|| Token.contains("...")
		|| Token.contains("://")
		|| Token.starts_with('@')
		|| Token.starts_with("vs/")
		|| !Token.contains('/')
	{
		return false;
	}

	Token.contains("Generated/") || Token.contains(".config/land/generated")
}

/// Whether a generated path reference resolves to an existing or declared
/// artifact.
fn Resolves(Root:&std::path::Path, Token:&str, Document:&str) -> bool {
	for Candidate in Candidates(Token, Document, Root) {
		if Exists(Root, &Candidate) || Is_Declared(&Candidate) {
			return true;
		}
	}

	false
}

/// Root-relative candidate paths for one reference token.
fn Candidates(Token:&str, Document:&str, Root:&std::path::Path) -> Vec<String> {
	let Token = Token.replace('\\', "/");

	if Token.starts_with("Element/")
		|| Token.starts_with("Substrate/")
		|| Token.starts_with("Documentation/")
		|| Token.starts_with(".config/")
	{
		return vec![Normalize(&Token)];
	}

	let mut Out:Vec<String> = Vec::new();

	if let Some(Owner) = Element_Owner(Document) {
		Out.push(Normalize(&format!("Element/{Owner}/{Token}")));
	}

	Out.push(Normalize(&format!("Element/{Token}")));

	for Name in Element_Names(Root) {
		Out.push(Normalize(&format!("Element/{Name}/{Token}")));
	}

	let Directory =
		Document.rsplit_once('/').map(|(Each, _)| Each).unwrap_or("");

	Out.push(Normalize(&format!("{Directory}/{Token}")));

	Out.sort();

	Out.dedup();

	Out
}

/// Owning Element directory name when the document lives under
/// `Element/<Owner>/`.
fn Element_Owner(Document:&str) -> Option<&str> {
	Document
		.strip_prefix("Element/")?
		.split('/')
		.next()
		.filter(|Each| !Each.is_empty())
}

/// Sorted Element directory names under the repository root.
fn Element_Names(Root:&std::path::Path) -> Vec<String> {
	let mut Names:Vec<String> = Hosted::Workspace::Element_Directories(Root)
		.into_iter()
		.filter_map(|Each| {
			Each.file_name().and_then(|Name| Name.to_str()).map(String::from)
		})
		.collect();

	Names.sort();

	Names
}

/// Whether a root-relative path exists on disk (file or directory).
fn Exists(Root:&std::path::Path, Candidate:&str) -> bool {
	!Candidate.is_empty() && Root.join(Candidate).exists()
}

/// Whether a path is declared as a ledger input/output or a directory prefix of
/// one.
fn Is_Declared(Candidate:&str) -> bool {
	let Candidate = Candidate.trim_end_matches('/');

	if Candidate.is_empty() {
		return false;
	}

	let Covered = |Raw:&str| -> bool {
		let Declared =
			Raw.split('#').next().unwrap_or(Raw).trim().trim_end_matches('/');

		if Declared.is_empty() {
			return false;
		}

		Candidate == Declared
			|| Candidate.starts_with(&format!("{Declared}/"))
			|| Declared.starts_with(&format!("{Candidate}/"))
	};

	for Each in ::GeneratorRegistry::Generators() {
		if Each.Outputs.iter().chain(Each.Inputs.iter()).any(|Raw| Covered(Raw))
		{
			return true;
		}
	}

	for Each in ::GeneratorRegistry::Derivations() {
		if Each
			.Ledger
			.Outputs
			.iter()
			.chain(Each.Ledger.Inputs.iter())
			.any(|Raw| Covered(Raw))
		{
			return true;
		}
	}

	for Each in ::GeneratorRegistry::Other_Artifacts() {
		if Each
			.Ledger
			.Outputs
			.iter()
			.chain(Each.Ledger.Inputs.iter())
			.any(|Raw| Covered(Raw))
		{
			return true;
		}
	}

	false
}

/// Normalize `.` and `..` path segments and drop empty segments.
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

/// Inline code spans on one Markdown line.
fn Backticked_Tokens(Line:&str) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	let mut Chars = Line.chars();

	while let Some(Character) = Chars.next() {
		if Character != '`' {
			continue;
		}

		let mut Token = String::new();

		let mut Closed = false;

		for Inner in Chars.by_ref() {
			if Inner == '`' {
				Closed = true;

				break;
			}

			Token.push(Inner);
		}

		if Closed {
			Out.push(Token);
		}
	}

	Out
}

/// Markdown link targets on one line (`](target)`).
fn Link_Targets(Line:&str) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	let mut Rest = Line;

	while let Some(At) = Rest.find("](") {
		let After = &Rest[At + 2..];

		let Some(End) = After.find(')') else {
			break;
		};

		let Target = After[..End]
			.split_whitespace()
			.next()
			.unwrap_or("")
			.trim_matches(|Character| Character == '<' || Character == '>');

		if !Target.is_empty()
			&& !Target.starts_with("http")
			&& !Target.starts_with("mailto:")
			&& !Target.starts_with('#')
		{
			Out.push(Target.to_string());
		}

		Rest = &After[End + 1..];
	}

	Out
}

#[cfg(test)]
mod Tests {
	use super::{
		Backticked_Tokens,
		Clean_Token,
		Is_Generated_Reference,
		Link_Targets,
		Normalize,
	};

	#[test]
	fn BacktickedTokensReadInlineCodeSpans() {
		let Tokens = Backticked_Tokens(
			"the `Element/Mountain/Configuration/Generated/Surface/` tree and `plain`",
		);

		assert_eq!(Tokens.len(), 2);

		assert_eq!(
			Tokens[0],
			"Element/Mountain/Configuration/Generated/Surface/"
		);
	}

	#[test]
	fn GeneratedReferencesExcludeTemplatesAndUpstreamPaths() {
		assert!(Is_Generated_Reference(
			"Element/Mountain/Configuration/Generated/Surface/Surfaces.rs"
		));

		assert!(!Is_Generated_Reference(
			"Element/Mountain/Configuration/Generated/Surface/<surface>.rs"
		));

		assert!(!Is_Generated_Reference(
			"vs/platform/agentHost/generated/codexProtocol.ts"
		));

		assert!(!Is_Generated_Reference(
			"@codeeditorland/common/Generated/ProductIdentity.js"
		));
	}

	#[test]
	fn CleanTokenStripsFragmentsAndPunctuation() {
		assert_eq!(
			Clean_Token(
				"Element/Common/TypeScript/Generated/ProductIdentity.ts#L1"
			),
			"Element/Common/TypeScript/Generated/ProductIdentity.ts"
		);

		assert_eq!(
			Clean_Token("<Element/Common/Generated/Foo.rs>"),
			"<Element/Common/Generated/Foo.rs>"
		);

		assert!(!Is_Generated_Reference("<Element/Common/Generated/Foo.rs>"));
	}

	#[test]
	fn NormalizeResolvesParentSegments() {
		assert_eq!(
			Normalize(
				"Element/Mountain/Configuration/../Configuration/Generated/Surface"
			),
			"Element/Mountain/Configuration/Generated/Surface"
		);
	}

	#[test]
	fn LinkTargetsReadRelativeTargets() {
		let Targets = Link_Targets(
			"see [`SkyChannels.ts`](../../../Element/Sky/Source/Function/Generated/SkyChannels.ts)",
		);

		assert_eq!(Targets.len(), 1);

		assert!(Targets[0].ends_with("Generated/SkyChannels.ts"));
	}
}

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Relative_To, Walk, Walk_Options},
};
