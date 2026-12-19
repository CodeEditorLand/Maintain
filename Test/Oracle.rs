//! # Maintain::Test::Oracle: tests for `Rest::Oracle`
//!
//! ## Contract
//!
//! - `Oracle::Fn(<Text>, <Path>, <Revision>)`: reports schema
//!   `Maintain.Oracle/2`, status `ObservedSyntaxPlusSameFileHeritage`, language
//!   `typescript`, source SHA-256, the fixture's top-level declaration kinds
//!   (interface, class, enum, type alias, variable), members, parameters,
//!   types, proxies, imports, exports and byte evidence.
//! - `MUST` mark same-file base members `Inherited`, name external heritage in
//!   `Unresolved`, and record byte offsets as UTF-8.
//! - Refuses an unparseable source, an unsupported extension, and a duplicate
//!   top-level name (mechanism: `Result` carrying the diagnostic).
//! - `Oracle::Tree(<Working>)`: walks the tree, skips failed modules, counts
//!   non-source extensions, and returns sorted paths.
//! - `Oracle::Git::Open(<Path>, <Revision>)`: requires a full 40-character
//!   commit ID and reads the pinned blob rather than the working tree.
//!
//! ## Limits
//!
//! - Fixture tests are always-on; the git-backed tests are ignored and read the
//!   pinned upstream checkout only when run explicitly.
//! - `Tree` observes whatever tree it is given, so its label is not a verified
//!   revision unless the source is git-backed.
//! - Nothing at this level: an assertion failure fails the test.
//!
//! Test harness: the test functions share the `Fixture`, `Read`, `Named` and
//! `Member` fixtures.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::Path;

use Maintain::Oracle;

/// A module carrying every declaration kind, one same-file base, two external
/// heritage names, a proxy binding, two imports and two export forms.
/// Deliberately unindented, so an assertion can name a byte offset.
const Fixture:&str = "\
import { Uri } from '../../base/common/uri.js';

import type { IDisposable } from '../../base/common/lifecycle.js';

export interface BaseShape {

dispose(): void;
}

export interface HoverShape extends BaseShape {

$provideHover(handle: number, resource: UriComponents, position: IPosition, \
                      context: languages.HoverContext<{ id: number }> | \
                      undefined, token: CancellationToken): \
                      Promise<HoverWithId | undefined>;

optional?: string;
}

export class Client extends BaseClient implements IDisposable {

channel: string;

constructor() {}

static create(): Client { return new Client(); }

stat(resource: string): Promise<number> { return this.channel.length; }
}

export enum FileType {

Unknown = 0,

File = 1,
}

export type Position = { line: number; character: number };

export const MainContext = {

Main: createProxyIdentifier<HoverShape>('Main'),
};

export { Uri };

export default Client;

";

/// Run the Oracle over `src/protocol.ts` and return the report, panicking on
/// refusal.
fn Read(Text:&str) -> Oracle::Report {
	match Oracle::Fn(
		Text,
		"src/protocol.ts",
		"0123456789012345678901234567890123456789",
	) {
		Ok(It) => It,

		Err(Cause) => panic!("{}", Cause),
	}
}

/// Find the declaration named `Name`, panicking when absent.
fn Named<'a>(Report:&'a Oracle::Report, Name:&str) -> &'a Oracle::Declaration {
	match Report.Declarations.iter().find(|Each| Each.Name == Name) {
		Some(It) => It,

		None => panic!("{} is not declared", Name),
	}
}

/// Find the member named `Name`, panicking when absent.
fn Member<'a>(
	Declaration:&'a Oracle::Declaration,

	Name:&str,
) -> &'a Oracle::Member {
	match Declaration.Members.iter().find(|Each| Each.Name == Name) {
		Some(It) => It,

		None => panic!("{} is not a member", Name),
	}
}

/// Assert every top-level declaration kind is reported with schema, status,
/// language and source digest.
#[test]
fn EveryTopLevelDeclarationKindIsReported() {
	let Report = Read(Fixture);

	assert_eq!(Named(&Report, "HoverShape").Kind, Oracle::Kind::Interface);

	assert_eq!(Named(&Report, "BaseShape").Kind, Oracle::Kind::Interface);

	assert_eq!(Named(&Report, "Client").Kind, Oracle::Kind::Class);

	assert_eq!(Named(&Report, "FileType").Kind, Oracle::Kind::Enum);

	assert_eq!(Named(&Report, "Position").Kind, Oracle::Kind::TypeAlias);

	assert_eq!(Named(&Report, "MainContext").Kind, Oracle::Kind::Variable);

	assert_eq!(Report.Schema, "Maintain.Oracle/2");

	assert_eq!(Report.Status, "ObservedSyntaxPlusSameFileHeritage");

	assert_eq!(Report.Language, "typescript");

	assert_eq!(Report.SourceSha256.len(), 64);
}

/// Assert a same-file base resolves and its members arrive as `Inherited`
/// without an unresolved obligation.
#[test]
fn SameFileBaseMembersArriveMarkedInherited() {
	let Report = Read(Fixture);

	let Shape = Named(&Report, "HoverShape");

	assert_eq!(Shape.Heritage, vec!["BaseShape".to_string()]);

	assert_eq!(
		Member(Shape, "$provideHover").Coverage,
		Oracle::Coverage::Declared
	);

	assert_eq!(Member(Shape, "optional").Coverage, Oracle::Coverage::Declared);

	assert_eq!(Member(Shape, "dispose").Coverage, Oracle::Coverage::Inherited);

	// The base resolved, so it must not also be reported as an obligation.
	assert!(!Report.Unresolved.iter().any(|Each| Each.contains("BaseShape")));
}

/// Assert external heritage names are recorded and reported as unresolved.
#[test]
fn ExternalHeritageIsNamedNotDescribed() {
	let Report = Read(Fixture);

	let Client = Named(&Report, "Client");

	assert_eq!(
		Client.Heritage,
		vec!["BaseClient".to_string(), "IDisposable".to_string()]
	);

	assert!(Report.Unresolved.contains(
		&"heritage BaseClient not declared in this file".to_string()
	));

	assert!(Report.Unresolved.contains(
		&"heritage IDisposable not declared in this file".to_string()
	));
}

/// Assert a five-parameter method keeps every parameter name, optionality and
/// type text.
#[test]
fn FiveParameterOperationKeepsEveryParameterAndItsText() {
	let Report = Read(Fixture);

	let Hover = Member(Named(&Report, "HoverShape"), "$provideHover");

	assert_eq!(Hover.Kind, Oracle::MemberKind::Method);

	assert_eq!(Hover.Parameters.len(), 5);

	assert_eq!(Hover.Parameters[0].Name, "handle");

	assert_eq!(Hover.Parameters[0].Type.as_deref(), Some("number"));

	// Required, and its type is a union with undefined: two separate facts.
	assert_eq!(Hover.Parameters[3].Name, "context");

	assert_eq!(Hover.Parameters[3].Optional, false);

	assert_eq!(
		Hover.Parameters[3].Type.as_deref(),
		Some("languages.HoverContext<{ id: number }> | undefined")
	);

	assert_eq!(Hover.Parameters[4].Name, "token");

	assert_eq!(Hover.Parameters[4].Type.as_deref(), Some("CancellationToken"));

	assert_eq!(Hover.Type.as_deref(), Some("Promise<HoverWithId | undefined>"));
}

/// Assert an optional property signature is reported with its kind and type.
#[test]
fn OptionalPropertySignatureIsAMemberWithItsType() {
	let Report = Read(Fixture);

	let Optional = Member(Named(&Report, "HoverShape"), "optional");

	assert_eq!(Optional.Kind, Oracle::MemberKind::Property);

	assert_eq!(Optional.Optional, true);

	assert_eq!(Optional.Type.as_deref(), Some("string"));
}

/// Assert a class reports its constructor, static method, property and
/// instance method.
#[test]
fn ClassMembersIncludeConstructorStaticAndProperty() {
	let Report = Read(Fixture);

	let Client = Named(&Report, "Client");

	assert_eq!(
		Member(Client, "constructor").Kind,
		Oracle::MemberKind::Constructor
	);

	assert_eq!(Member(Client, "create").Kind, Oracle::MemberKind::Method);

	assert_eq!(Member(Client, "create").Static, true);

	assert_eq!(Member(Client, "create").Type.as_deref(), Some("Client"));

	assert_eq!(Member(Client, "channel").Kind, Oracle::MemberKind::Property);

	assert_eq!(Member(Client, "channel").Static, false);

	assert_eq!(Member(Client, "channel").Type.as_deref(), Some("string"));

	let Stat = Member(Client, "stat");

	assert_eq!(Stat.Parameters.len(), 1);

	assert_eq!(Stat.Parameters[0].Name, "resource");

	assert_eq!(Stat.Type.as_deref(), Some("Promise<number>"));
}

/// Assert enum members carry their initialiser text.
#[test]
fn EnumMembersCarryTheirInitialisers() {
	let Report = Read(Fixture);

	let Enumeration = Named(&Report, "FileType");

	assert_eq!(Enumeration.Members.len(), 2);

	assert_eq!(
		Member(Enumeration, "Unknown").Kind,
		Oracle::MemberKind::EnumMember
	);

	assert_eq!(Member(Enumeration, "Unknown").Type.as_deref(), Some("0"));

	assert_eq!(Member(Enumeration, "File").Type.as_deref(), Some("1"));
}

/// Assert a type alias records its target type text.
#[test]
fn TypeAliasRecordsItsTarget() {
	let Report = Read(Fixture);

	assert_eq!(
		Named(&Report, "Position").Target.as_deref(),
		Some("{ line: number; character: number }")
	);
}

/// Assert a proxy binding reports its context, property, proxy and shape.
#[test]
fn ProxyBindingCarriesItsContextAndShape() {
	let Report = Read(Fixture);

	assert_eq!(Report.Proxies.len(), 1);

	assert_eq!(Report.Proxies[0].Context, "MainContext");

	assert_eq!(Report.Proxies[0].Property, "Main");

	assert_eq!(Report.Proxies[0].Proxy, "Main");

	assert_eq!(Report.Proxies[0].Shape, "HoverShape");
}

/// Assert imports record specifier names and whether they are type-only.
#[test]
fn ImportsRecordSpecifierNamesAndTypeOnly() {
	let Report = Read(Fixture);

	assert_eq!(Report.Imports.len(), 2);

	assert_eq!(Report.Imports[0].Specifier, "../../base/common/uri.js");

	assert_eq!(Report.Imports[0].Names, vec!["Uri".to_string()]);

	assert_eq!(Report.Imports[0].TypeOnly, false);

	assert_eq!(Report.Imports[1].Specifier, "../../base/common/lifecycle.js");

	assert_eq!(Report.Imports[1].Names, vec!["IDisposable".to_string()]);

	assert_eq!(Report.Imports[1].TypeOnly, true);
}

/// Assert exports record both named and default forms.
#[test]
fn ExportsRecordNamedAndDefaultForms() {
	let Report = Read(Fixture);

	assert!(Report.Exports.contains(&"Uri".to_string()));

	assert!(Report.Exports.contains(&"default".to_string()));
}

/// Assert member evidence spans the exact declared bytes and carries distinct
/// source and span digests.
#[test]
fn EvidenceSpanSlicesTheDeclaredBytes() {
	let Report = Read(Fixture);

	let Evidence =
		&Member(Named(&Report, "HoverShape"), "$provideHover").Evidence;

	let Bytes =
		&Fixture[Evidence.StartByte as usize..Evidence.EndByte as usize];

	assert!(Bytes.starts_with("$provideHover("));

	assert!(Bytes.contains(
		"token: CancellationToken): Promise<HoverWithId | undefined>"
	));

	// The span begins where the declaration begins, by byte.
	assert_eq!(
		Evidence.StartByte as usize,
		Fixture.find("$provideHover").expect("the fixture declares it")
	);

	assert_eq!(Evidence.SourceSha256, Report.SourceSha256);

	assert_ne!(Evidence.SpanSha256, Evidence.SourceSha256);

	assert_eq!(Evidence.SpanSha256.len(), 64);
}

/// Assert evidence offsets count UTF-8 bytes, not UTF-16 code units.
#[test]
fn ByteOffsetsAreUtf8NotUtf16() {
	// The emoji is four UTF-8 bytes and two UTF-16 code units, so a UTF-16
	// offset would land two bytes short of the declaration.
	let Text = "// \u{1F600}\ninterface Shape {\n$ping(): void;\n}\n";

	let Report = Read(Text);

	let Ping = Member(Named(&Report, "Shape"), "$ping");

	assert_eq!(
		Ping.Evidence.StartByte as usize,
		Text.find("$ping").expect("the fixture declares it")
	);

	assert_eq!(Ping.Evidence.StartLine, 3);
}

/// Assert an unparseable source is refused with a parse diagnostic message.
#[test]
fn ASourceThatDoesNotParseIsRefused() {
	match Oracle::Fn(
		"const = ;",
		"broken.ts",
		"0123456789012345678901234567890123456789",
	) {
		Ok(_) => panic!("an unparseable source produced a report"),

		Err(Cause) => assert!(Cause.contains("parse diagnostics"), "{}", Cause),
	}
}

/// Assert an unsupported extension is refused rather than read as TypeScript.
#[test]
fn AnUnsupportedExtensionIsRefusedNotGuessed() {
	match Oracle::Fn("", "view.vue", "0123456789012345678901234567890123456789")
	{
		Ok(_) => panic!("a .vue file was read as TypeScript"),

		Err(Cause) => {
			assert!(Cause.contains("unsupported extension"), "{}", Cause)
		},
	}
}

/// Assert a name declared twice is refused with a diagnostic naming the
/// duplicate.
#[test]
fn ANameDeclaredTwiceIsRefused() {
	let Broken =
		format!("{}\ninterface HoverShape {{ $again(): void; }}\n", Fixture);

	match Oracle::Fn(
		&Broken,
		"broken.ts",
		"0123456789012345678901234567890123456789",
	) {
		Ok(_) => panic!("a duplicated interface was accepted"),

		Err(Cause) => assert!(Cause.contains("declared twice"), "{}", Cause),
	}
}

/// Assert `Tree` skips a module that fails to parse and counts non-source
/// files without listing them as skipped.
#[test]
fn TreeSkipsFailedModulesAndOnlyCountsNonSourceFiles() {
	let Root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("Oracle-Tree");

	match std::fs::remove_dir_all(&Root) {
		Ok(_) => {},

		Err(_) => {},
	}

	std::fs::create_dir_all(&Root).expect("fixture root");

	std::fs::write(
		Root.join("good.ts"),
		"export interface Good { run(): void; }\n",
	)
	.expect("good module");

	std::fs::write(Root.join("broken.ts"), "const = ;\n")
		.expect("broken module");

	std::fs::write(Root.join("view.vue"), "<template></template>\n")
		.expect("unsupported module");

	let Corpus = Oracle::Tree(&Oracle::Working {
		Label:"0123456789012345678901234567890123456789".to_string(),

		Root:Root.clone(),
	});

	assert_eq!(Corpus.Modules.len(), 1);

	assert_eq!(Corpus.Modules[0].Path, "good.ts");

	assert_eq!(Corpus.Declarations(), 1);

	assert_eq!(Corpus.Proxies(), 0);

	// A module that failed to parse is a skip; a file that is not source at all
	// is only counted, so the skip list keeps meaning "these could not be
	// read".
	assert_eq!(Corpus.Skipped.len(), 1);

	assert_eq!(Corpus.Skipped[0].Path, "broken.ts");

	assert!(!Corpus.Skipped[0].Reason.is_empty());

	assert_eq!(Corpus.Ignored.get("vue"), Some(&1));
}

/// Assert source paths are returned in sorted order regardless of filesystem
/// traversal order.
#[test]
fn WorkingPathsAreSortedSoACorpusIsDeterministic() {
	let Root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("Oracle-Sorted");

	match std::fs::remove_dir_all(&Root) {
		Ok(_) => {},

		Err(_) => {},
	}

	std::fs::create_dir_all(&Root).expect("fixture root");

	for Each in ["c.ts", "a.ts", "b.ts"] {
		std::fs::write(
			Root.join(Each),
			"export interface X { run(): void; }\n",
		)
		.expect(Each);
	}

	let Holder =
		Oracle::Working { Label:"sorted".to_string(), Root:Root.clone() };

	// Traversal order is not a canonical identity: the paths must not depend on
	// the order the filesystem happens to return them in.
	let Paths = Oracle::Source::Paths(&Holder).expect("paths");

	assert_eq!(
		Paths,
		vec!["a.ts".to_string(), "b.ts".to_string(), "c.ts".to_string()]
	);
}

/// Assert a short revision is refused with a message naming the full
/// 40-character commit ID requirement.
#[test]
fn AShortRevisionIsRefusedByTheGitSource() {
	match Oracle::Git::Open(Path::new("."), "ae1b7c7c062") {
		Ok(_) => panic!("a short revision was accepted"),

		Err(Cause) => {
			assert!(Cause.contains("full 40-character commit ID"), "{}", Cause)
		},
	}
}

/// Assert the git source reads the pinned commit's sorted blobs and refuses a
/// path outside the commit; skipped without an upstream checkout.
#[test]
#[ignore = "reads the pinned upstream repository"]
fn GitSourceReadsThePinnedBlobNotTheWorkingTree() {
	const Pin:&str = "ae1b7c7c0623bca7060a32be5702ef7a99716391";

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor");

	match Root.is_dir() {
		true => {},

		false => {
			eprintln!("no checkout at {}", Root.display());

			return;
		},
	}

	let Holder = match Oracle::Git::Open(&Root, Pin) {
		Ok(It) => It,

		Err(Cause) => panic!("{}", Cause),
	};

	assert_eq!(Oracle::Source::Revision(&Holder), Pin);

	let Paths = Oracle::Source::Paths(&Holder).expect("paths");

	assert!(Paths.len() > 1000, "the pin exposes {} blobs", Paths.len());

	// Sorted, and every path is one the commit knows - not a directory listing.
	assert!(Paths.windows(2).all(|Pair| Pair[0] <= Pair[1]));

	let Text = Oracle::Source::Read(
		&Holder,
		"src/vs/workbench/api/common/extHost.protocol.ts",
	)
	.expect("the protocol module");

	assert!(Text.contains("createProxyIdentifier"));

	// A path outside the commit is a refusal, never an empty read.
	assert!(Oracle::Source::Read(&Holder, "src/does/not/exist.ts").is_err());
}

/// Runs the whole pinned checkout. Ignored by default: it reads thousands of
/// files, so it is a deliberate act rather than part of the unit gate. Run it
/// with `cargo test -p Maintain --test Oracle -- --ignored --nocapture`.
#[test]
#[ignore = "reads the whole upstream checkout"]
fn TheWholePinnedCheckoutIsScanned() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor");

	match Root.is_dir() {
		true => {},

		false => {
			eprintln!("no checkout at {}", Root.display());

			return;
		},
	}

	// The label is a claim about the working tree, not a verified pin: `Tree`
	// observes whatever the source hands it. A Git-backed source is what turns
	// the revision into a fact.
	let Corpus = Oracle::Tree(&Oracle::Working {
		Label:"ae1b7c7c0623bca7060a32be5702ef7a99716391".to_string(),

		Root:Root.clone(),
	});

	let Parsed:usize = Corpus.Modules.len();

	let Skipped:usize = Corpus.Skipped.len();

	println!(
		"modules={} declarations={} proxies={} skipped={} ignored={}",
		Parsed,
		Corpus.Declarations(),
		Corpus.Proxies(),
		Skipped,
		Corpus.Ignored.values().sum::<usize>()
	);

	for Each in &Corpus.Ignored {
		println!("  ignored .{}: {}", Each.0, Each.1);
	}

	for Each in Corpus.Skipped.iter().take(10) {
		println!("  skipped {}: {}", Each.Path, Each.Reason);
	}

	assert!(Parsed > 1000, "the scan read {} modules", Parsed);

	// The general path must still find the surface the specialised extractor
	// measured: 172 proxy bindings in the protocol module alone.
	let Protocol = Corpus
		.Modules
		.iter()
		.find(|Each| Each.Path.ends_with("extHost.protocol.ts"))
		.expect("the protocol module was not scanned");

	assert_eq!(Protocol.Proxies.len(), 172);
}
