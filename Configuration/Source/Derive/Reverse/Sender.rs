//! # Derive::Reverse::Sender: Mountain/Vine sender evidence for reverse keys
//!
//! ## Contract
//!
//! - `Collect(LandRoot:&Path) -> Type<Found>`: walk
//!   `Element/Mountain/Configuration/Source` for `.rs` files in sorted order,
//!   strip comments, resolve every reverse send call
//!   (`SendNotificationToSideCar`, `SendRequestToSideCar`, Vine
//!   `SendNotification::Fn` / `SendRequest::Fn`, `ProxyCocoon`,
//!   `SendCocoonNotification`, `SendDocumentMetadata`,
//!   `SendTerminalProviderRequest`, `Forward::Request_Method`,
//!   `Forward::Request_Method_With_Handle`, `Hierarchy::Request`,
//!   `Resolve::Fn`, `FallbackMethod`, `DispatchSideCarRequest`, the
//!   language-feature `$provide*`/`$prepare*` literals, the `fs.*` literals and
//!   the `$treeView:*` literals) and return every key with its sender files and
//!   sender kinds.
//! - `Fn(LandRoot:&Path, Keys:&[String]) -> Type<BTreeMap<String,
//!   Vec<String>>>`: the literal witness scan for `Source`: keep the files that
//!   name a send helper and record each requested key whose quoted literal
//!   appears there.
//! - `MUST` return the file list per key sorted and slash-normalised relative
//!   to the Mountain source tree (mechanism: `sort` and `Relative`).
//! - `MUST` resolve `format!` templates and `Target::Enum::<Variant>` prefixes
//!   so `ProxyCocoon(Target::Enum::ExtHostX, "$method", ...)` yields
//!   `ExtHostX$method` and `SendNotificationToSideCar(...,
//!   format!("ExtHostX${}", Suffix), ...)` yields the expanded key (mechanism:
//!   `Resolve_Format`/`Resolve_Prefix`).
//! - Refuses an unreadable `.rs` file as `Enum::IO` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The Rust scan is a comment-stripping, balanced-parenthesis extractor, not
//!   a Rust parser. A method produced through an expression the resolver does
//!   not understand is ignored; its key must be authored in `RouteKeyGroups` or
//!   its target in `RouteBindings`.
//! - Does not resolve inherited interface methods or trait defaults; the
//!   protocol index records only the declared members.
//! - Does not scan `InvokeProviderMethod::Fn` directly: its method argument is
//!   passed dynamically by `Forward::Request_Method*` and `Resolve::Fn`, whose
//!   literal callers are scanned instead (plus the `InvokeProvider.rs`
//!   `$provide*`/`$prepare*` literal table).
//! - Does not scan `Element/Vine`: Vine client helpers used by Mountain live
//!   under Mountain's `Vine/` subtree and are covered by the walk.
//!
//! Because: the derived route keys must come from what Mountain actually
//! sends, while the literal witness scan keeps the emitted `Source` stable.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use regex::Regex;

use crate::Runtime::Error::{Enum, Result::Type};

/// The Mountain source tree the sender scan reads.
const Mountain:&str = "Element/Mountain/Configuration/Source";

/// The reverse send helper names that mark a file as a sender file for the
/// literal witness scan.
const Markers:&[&str] = &[
	"SendNotificationToSideCar",
	"SendRequestToSideCar",
	"SendNotification::Fn",
	"SendRequest::Fn",
	"SendNotification",
	"SendRequest",
	"ProxyCocoon",
	"SendCocoonNotification",
	"SendDocumentMetadata",
	"SendTerminalProviderRequest",
	"Forward::Request_Method",
	"Forward::Request_Method_With_Handle",
	"Hierarchy::Request",
	"Resolve::Fn",
	"FallbackMethod",
	"DispatchSideCarRequest",
];

/// Every sender key the extractor found, with its sender files and kinds.
pub struct Found {
	/// Key to the slash-normalised sender files that witness it.
	pub Keys:BTreeMap<String, Vec<String>>,

	/// Key to the sender kinds (`Notification`/`Request`) seen for it.
	pub Kinds:BTreeMap<String, BTreeSet<String>>,
}

/// One parsed Rust call: callee name, byte index and top-level arguments.
struct Call {
	Name:String,

	Index:usize,

	Args:Vec<String>,
}

/// The compiled patterns one sender scan reuses.
struct Patterns {
	Prefilter:Regex,

	Send:Regex,

	Helper:Regex,

	Language:Regex,

	Resolve:Regex,

	Format:Regex,

	Prefix:Regex,

	Literal:Regex,

	Suffix:Regex,

	Invoke:Regex,

	Fs:Regex,

	TreeView:Regex,
}

impl Patterns {
	/// Compile the scan patterns.
	fn Fn() -> Type<Self> {
		let Build = |Source:&str| -> Type<Regex> {
			Regex::new(Source)
				.map_err(|Why| Enum::Manifest(format!("reverse sender: {Why}")))
		};

		Ok(Self {
			Prefilter:Build(
				r#"(?:SendNotification|SendRequest|ProxyCocoon|SendCocoonNotification|SendDocumentMetadata|Request_Method|Hierarchy::Request|Resolve::Fn|DispatchSideCarRequest|FallbackMethod|"fs\.|"\$treeView:)"#,
			)?,

			Send:Build(
				r"(?:SendNotificationToSideCar|SendRequestToSideCar|SendNotification::Fn|SendRequest::Fn|ProxyCocoon|SendRequest|SendNotification)\s*\(",
			)?,

			Helper:Build(
				r"(?:SendCocoonNotification|SendDocumentMetadata|SendTerminalProviderRequest)\s*\(",
			)?,

			Language:Build(
				r"(?:Forward::Request_Method_With_Handle|Forward::Request_Method|Hierarchy::Request)\s*\(",
			)?,

			Resolve:Build(
				r"Resolve::Fn\s*\(",
			)?,

			Format:Build(r"format!")?,

			Prefix:Build(r"(?:Target|IPCTarget)::Enum::([A-Za-z0-9_]+)")?,

			Literal:Build(r#"^"([^"]*)"$"#)?,

			Suffix:Build(r"\.(to_string|to_owned|clone|into)\(\)\s*$")?,

			Invoke:Build(
				r#""(\$(?:provide|prepare|resolveRenameLocation)[A-Za-z0-9]+)""#,
			)?,

			Fs:Build(r#""fs\.[a-z][A-Za-z0-9]*""#)?,

			TreeView:Build(r#""(\$treeView:[A-Za-z]+)""#)?,
		})
	}
}

/// Collect every reverse sender key in the Mountain source tree.
///
/// # Errors
///
/// Returns `Enum::IO` when a `.rs` file cannot be read and `Enum::Manifest`
/// when a scan pattern does not compile.
pub fn Collect(LandRoot:&Path) -> Type<Found> {
	let Root = LandRoot.join(Mountain);

	let Patterns = Patterns::Fn()?;

	let mut Files:Vec<PathBuf> = Vec::new();

	Walk(&Root, &mut Files);

	Files.sort();

	let mut Out = Found { Keys:BTreeMap::new(), Kinds:BTreeMap::new() };

	for File in Files {
		let Raw = std::fs::read_to_string(&File).map_err(Enum::IO)?;

		if !Patterns.Prefilter.is_match(&Raw) {
			continue;
		}

		let Text = Strip_Comments(&Raw);

		let Relative = Relative(&Root, &File);

		for Call in Find_Calls(&Text, &Patterns.Send) {
			if Call.Args.len() < 2 {
				continue;
			}

			if Call.Name == "ProxyCocoon" {
				if Call.Args.len() < 3 {
					continue;
				}

				let Prefix =
					Resolve_Prefix(&Call.Args[1], &Text, Call.Index, &Patterns);

				let Suffix = Resolve_Method_Expr(
					&Call.Args[2],
					&Text,
					Call.Index,
					&Patterns,
				);

				if let (Some(Prefix), (true, Suffix)) = (Prefix, Suffix) {
					Add(
						&mut Out,
						&format!("{Prefix}${Suffix}"),
						&Relative,
						None,
					);
				}

				continue;
			}

			let Resolved = Resolve_Method_Expr(
				&Call.Args[1],
				&Text,
				Call.Index,
				&Patterns,
			);

			if let (true, Method) = Resolved {
				let Kind = match Call.Name.contains("Notification") {
					true => Some("Notification"),

					false => {
						match Call.Name.contains("Request") {
							true => Some("Request"),

							false => None,
						}
					},
				};

				Add(&mut Out, &Method, &Relative, Kind);
			}
		}

		for Call in Find_Calls(&Text, &Patterns.Helper) {
			if Call.Args.len() < 2 {
				continue;
			}

			let Resolved = Resolve_Method_Expr(
				&Call.Args[1],
				&Text,
				Call.Index,
				&Patterns,
			);

			if let (true, Method) = Resolved {
				let Kind = match Call.Name == "SendCocoonNotification"
					|| Call.Name == "SendDocumentMetadata"
				{
					true => Some("Notification"),

					false => Some("Request"),
				};

				Add(&mut Out, &Method, &Relative, Kind);
			}
		}

		for Call in Find_Calls(&Text, &Patterns.Language) {
			if Call.Args.len() < 4 {
				continue;
			}

			let Resolved = Resolve_Method_Expr(
				&Call.Args[3],
				&Text,
				Call.Index,
				&Patterns,
			);

			if let (true, Method) = Resolved {
				Add(&mut Out, &Method, &Relative, Some("Request"));
			}
		}

		for Call in Find_Calls(&Text, &Patterns.Resolve) {
			if Call.Args.len() < 3 {
				continue;
			}

			let Resolved = Resolve_Method_Expr(
				&Call.Args[2],
				&Text,
				Call.Index,
				&Patterns,
			);

			if let (true, Method) = Resolved {
				Add(&mut Out, &Method, &Relative, Some("Request"));
			}
		}

		if Relative.ends_with("FeatureMethods/InvokeProvider.rs") {
			for Each in Patterns.Invoke.captures_iter(&Text) {
				if let Some(Match) = Each.get(1) {
					Add(&mut Out, Match.as_str(), &Relative, None);
				}
			}
		}

		if Relative == "Environment/FileSystemProvider/Bridge.rs" {
			for Each in Patterns.Fs.find_iter(&Text) {
				let Method = Each.as_str().trim_matches('"');

				Add(&mut Out, Method, &Relative, None);
			}
		}

		for Each in Patterns.TreeView.captures_iter(&Text) {
			if let Some(Match) = Each.get(1) {
				Add(&mut Out, Match.as_str(), &Relative, None);
			}
		}
	}

	for Each in Out.Keys.values_mut() {
		Each.sort();

		Each.dedup();
	}

	Ok(Out)
}

/// Witness every requested reverse key in the Mountain sender files.
///
/// # Errors
///
/// Returns `Enum::IO` when a `.rs` file cannot be read.
pub fn Fn(
	LandRoot:&Path,

	Keys:&[String],
) -> Type<BTreeMap<String, Vec<String>>> {
	let Root = LandRoot.join(Mountain);

	let mut Files:Vec<PathBuf> = Vec::new();

	Walk(&Root, &mut Files);

	Files.sort();

	let mut Out:BTreeMap<String, Vec<String>> = BTreeMap::new();

	for File in Files {
		let Text = std::fs::read_to_string(&File).map_err(Enum::IO)?;

		if !Markers.iter().any(|Each| Text.contains(*Each)) {
			continue;
		}

		let Relative = Relative(&Root, &File);

		for Key in Keys {
			let Literal = format!("\"{Key}\"");

			if !Text.contains(Literal.as_str()) {
				continue;
			}

			let Entry = Out.entry(Key.to_string()).or_default();

			if !Entry.contains(&Relative) {
				Entry.push(Relative.clone());
			}
		}
	}

	for Each in Out.values_mut() {
		Each.sort();
	}

	Ok(Out)
}

/// Record one resolved key with its file and optional sender kind.
fn Add(Out:&mut Found, Method:&str, File:&str, Kind:Option<&str>) {
	if Method.is_empty() {
		return;
	}

	let Entry = Out.Keys.entry(Method.to_string()).or_default();

	if !Entry.iter().any(|Each| Each == File) {
		Entry.push(File.to_string());
	}

	if let Some(Kind) = Kind {
		Out.Kinds
			.entry(Method.to_string())
			.or_default()
			.insert(Kind.to_string());
	}
}

/// Remove Rust line and block comments without touching string literals.
fn Strip_Comments(Text:&str) -> String {
	let mut Out = String::new();

	let mut Cursor = 0;

	let mut In_String = false;

	let mut In_Block = false;

	let mut In_Line = false;

	while Cursor < Text.len() {
		let Char = Text[Cursor..].chars().next().unwrap();

		let Length = Char.len_utf8();

		let Next = Text[Cursor + Length..].chars().next().unwrap_or('\0');

		if In_Line {
			if Char == '\n' {
				In_Line = false;

				Out.push(Char);
			}

			Cursor += Length;

			continue;
		}

		if In_Block {
			if Char == '*' && Next == '/' {
				In_Block = false;

				Cursor += Length + Next.len_utf8();

				continue;
			}

			Cursor += Length;

			continue;
		}

		if In_String {
			Out.push(Char);

			if Char == '\\' {
				if Cursor + Length < Text.len() {
					let Escaped =
						Text[Cursor + Length..].chars().next().unwrap();

					Out.push(Escaped);

					Cursor += Length + Escaped.len_utf8();

					continue;
				}
			} else if Char == '"' {
				In_String = false;
			}

			Cursor += Length;

			continue;
		}

		if Char == '/' && Next == '/' {
			In_Line = true;

			Cursor += Length + Next.len_utf8();

			continue;
		}

		if Char == '/' && Next == '*' {
			In_Block = true;

			Cursor += Length + Next.len_utf8();

			continue;
		}

		if Char == '"' {
			In_String = true;

			Out.push(Char);

			Cursor += Length;

			continue;
		}

		Out.push(Char);

		Cursor += Length;
	}

	Out
}

/// Find calls matching `Pattern` and split their top-level arguments.
fn Find_Calls(Text:&str, Pattern:&Regex) -> Vec<Call> {
	let mut Out:Vec<Call> = Vec::new();

	for Found in Pattern.find_iter(Text) {
		let Index = Found.start();

		let Preceding = Preceding_Chars(Text, Index, 8);

		let Trimmed = Preceding.trim_end();

		if Trimmed.ends_with("fn") && Trimmed.len() < Preceding.len() {
			continue;
		}

		let Open = match Text[Index..].find('(') {
			Some(Offset) => Index + Offset,

			None => continue,
		};

		let mut Depth:i32 = 0;

		let mut In_String = false;

		let mut Arg_Start = Open + 1;

		let mut Args:Vec<String> = Vec::new();

		let mut Cursor = Open;

		while Cursor < Text.len() {
			let Char = Text[Cursor..].chars().next().unwrap();

			let Length = Char.len_utf8();

			if In_String {
				if Char == '\\' {
					Cursor += Length;

					if Cursor < Text.len() {
						let Escaped = Text[Cursor..].chars().next().unwrap();

						Cursor += Escaped.len_utf8();
					}

					continue;
				}

				if Char == '"' {
					In_String = false;
				}

				Cursor += Length;

				continue;
			}

			if Char == '"' {
				In_String = true;

				Cursor += Length;

				continue;
			}

			if Char == '(' || Char == '[' || Char == '{' {
				Depth += 1;

				if Depth == 1 && Char == '(' {
					Arg_Start = Cursor + Length;
				}

				Cursor += Length;

				continue;
			}

			if Char == ')' || Char == ']' || Char == '}' {
				Depth -= 1;

				if Depth == 0 && Char == ')' {
					Args.push(Text[Arg_Start..Cursor].to_string());

					break;
				}

				Cursor += Length;

				continue;
			}

			if Char == ',' && Depth == 1 {
				Args.push(Text[Arg_Start..Cursor].to_string());

				Arg_Start = Cursor + Length;
			}

			Cursor += Length;
		}

		let Name = Found
			.as_str()
			.trim_end_matches(|Each:char| Each == '(' || Each.is_whitespace())
			.to_string();

		Out.push(Call { Name, Index, Args });
	}

	Out
}

/// The last `Count` characters before `Index`.
fn Preceding_Chars(Text:&str, Index:usize, Count:usize) -> String {
	let Start = Text[..Index]
		.char_indices()
		.rev()
		.nth(Count.saturating_sub(1))
		.map(|(Each, _)| Each)
		.unwrap_or(0);

	Text[Start..Index].to_string()
}

/// Finds the last `let <Variable> = <rhs>;` before `Before`.
fn Preceding_Assignment(
	Text:&str,

	Variable:&str,

	Before:usize,
) -> Option<(usize, String)> {
	let Source = format!(
		r"let\s+{}\s*(?::[^=]+)?=\s*([\s\S]*?);",
		regex::escape(Variable)
	);

	let Pattern = Regex::new(&Source).ok()?;

	let mut Found:Option<(usize, String)> = None;

	for Each in Pattern.captures_iter(Text) {
		let Whole = Each.get(0)?;

		if Whole.start() >= Before {
			break;
		}

		let Value = Each.get(1)?.as_str().trim().to_string();

		Found = Some((Whole.start(), Value));
	}

	Found
}

/// Whether `Value` is a plain Rust identifier.
fn Is_Identifier(Value:&str) -> bool {
	let mut Chars = Value.chars();

	let First = match Chars.next() {
		Some(Each) => Each,

		None => return false,
	};

	if !(First.is_ascii_alphabetic() || First == '_') {
		return false;
	}

	Chars.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
}

/// Strip the leading `&` and trailing conversion method from an expression.
fn Normalize(Expr:&str, Patterns:&Patterns) -> String {
	let Value = Expr.trim().trim_start_matches('&').trim();

	let Value = Patterns.Suffix.replace(Value, "");

	Value.trim().to_string()
}

/// Resolves a `Target::Enum::<Variant>` prefix expression.
fn Resolve_Prefix(
	Expr:&str,

	Text:&str,

	Before:usize,

	Patterns:&Patterns,
) -> Option<String> {
	if let Some(Each) = Patterns.Prefix.captures(Expr) {
		return Each.get(1).map(|Match| Match.as_str().to_string());
	}

	let Identifier = Expr.trim();

	if !Is_Identifier(Identifier) {
		return None;
	}

	let Assignment = Preceding_Assignment(Text, Identifier, Before)?;

	let Each = Patterns.Prefix.captures(&Assignment.1)?;

	Each.get(1).map(|Match| Match.as_str().to_string())
}

/// Resolves one `format!("...", ...)` method expression.
fn Resolve_Format(
	Expr:&str,

	Text:&str,

	Before:usize,

	Patterns:&Patterns,
) -> Option<String> {
	let Calls = Find_Calls(Expr, &Patterns.Format);

	let Call = Calls.first()?;

	if Call.Args.is_empty() {
		return None;
	}

	let Template = Call.Args[0].trim();

	let Literal = Patterns.Literal.captures(Template)?;

	let mut Out = Literal.get(1)?.as_str().to_string();

	for Arg in Call.Args.iter().skip(1) {
		if !Out.contains("{}") {
			break;
		}

		let Prefix = Resolve_Prefix(Arg, Text, Before, Patterns)?;

		Out = Out.replacen("{}", &Prefix, 1);
	}

	if Out.contains("{}") {
		return None;
	}

	Some(Out)
}

/// Resolves a direct string literal, `format!` or vocabulary constant.
fn Resolve_Direct(
	Expr:&str,

	Text:&str,

	Before:usize,

	Patterns:&Patterns,
) -> (bool, String) {
	let Value = Normalize(Expr, Patterns);

	if let Some(Each) = Patterns.Literal.captures(&Value) {
		return (
			true,
			Each.get(1)
				.map(|Match| Match.as_str().to_string())
				.unwrap_or_default(),
		);
	}

	if Value.starts_with("format!") {
		return match Resolve_Format(&Value, Text, Before, Patterns) {
			Some(Formatted) => (true, Formatted),

			None => (false, Value),
		};
	}

	if Value.contains("Store::Vocabulary::IPC::Url_Open_External") {
		return (true, String::from("url:openExternal"));
	}

	(false, Value)
}

/// Resolves a method argument expression at a call position.
fn Resolve_Method_Expr(
	Expr:&str,

	Text:&str,

	Before:usize,

	Patterns:&Patterns,
) -> (bool, String) {
	let Value = Normalize(Expr, Patterns);

	if Value.starts_with('"')
		|| Value.starts_with("format!")
		|| Value.contains("Store::Vocabulary")
	{
		return Resolve_Direct(&Value, Text, Before, Patterns);
	}

	if Is_Identifier(&Value) {
		if let Some((Index, RHS)) = Preceding_Assignment(Text, &Value, Before) {
			if RHS.starts_with('"')
				|| RHS.starts_with("format!")
				|| RHS.contains("Store::Vocabulary")
			{
				return Resolve_Direct(&RHS, Text, Index, Patterns);
			}
		}

		return (false, Value);
	}

	(false, Value)
}

/// Collect every `.rs` file under `Dir`, sorted per directory.
fn Walk(Dir:&Path, Out:&mut Vec<PathBuf>) {
	let Entries = match std::fs::read_dir(Dir) {
		Ok(Each) => Each,

		Err(_) => return,
	};

	let mut Paths:Vec<PathBuf> =
		Entries.filter_map(|Each| Each.ok()).map(|Each| Each.path()).collect();

	Paths.sort();

	for Path in Paths {
		if Path.is_dir() {
			Walk(&Path, Out);
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("rs")
		{
			Out.push(Path);
		}
	}
}

/// The slash-normalised path relative to `Root`.
fn Relative(Root:&Path, File:&Path) -> String {
	match File.strip_prefix(Root) {
		Ok(Each) => {
			Each.components()
				.map(|One| One.as_os_str().to_string_lossy().to_string())
				.collect::<Vec<_>>()
				.join("/")
		},

		Err(_) => File.to_string_lossy().replace('\\', "/"),
	}
}
