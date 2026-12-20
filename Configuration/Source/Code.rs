//! # Code: the typed code mode of the Console
//!
//! ## Contract
//!
//! - `Eval(Store:&Path, Line:&str, Watched:&mut usize) -> Result<(), String>`:
//!   split `Line` on top-level `;` and evaluate each segment against the store;
//!   `abilities` lists the registered forms.
//! - `MUST` split only on `;` outside quotes and brackets, so TypeScript
//!   snippets keep their semicolons.
//! - `MUST` resolve every form through the generated
//!   `Console::Commands::Classify` registry, never a hand-written list.
//! - Refuses an unknown form by printing the form and pointing at `abilities`
//!   (mechanism: `match` `None` arm).
//! - Refuses a name the store does not hold with a hole and its candidates,
//!   never a guess (mechanism: lookup `match`).
//!
//! ## Limits
//!
//! - Does not parse TypeScript or Rust semantics beyond the syntactic summary
//!   `Syntactic` returns; member and walk edges are name-based.
//! - Does not persist state; it reads the store and prints.
//!
//! Because: code mode answers type questions over the same derived schema
//! the Console reads, without leaving the store.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

/// Evaluate one code-mode line against the store; top-level `;` chains
/// commands.
///
/// # Errors
///
/// Returns `Err` when the store cannot be read or a dispatched command
/// refuses the request.
pub fn Eval(Store:&Path, Line:&str, Watched:&mut usize) -> Result<(), String> {

	for Segment in Segments(Line) {
		Eval_One(Store, Segment.trim(), Watched)?;
	}

	Ok(())
}

/// Split on `;` only outside quotes and brackets, so snippets keep their
/// semicolons while commands still chain.
fn Segments(Line:&str) -> Vec<&str> {

	let mut Out:Vec<&str> = Vec::new();

	let mut Start = 0usize;

	let mut Depth:i32 = 0;

	let mut Quote:Option<char> = None;

	let mut Escape = false;

	for (At, Ch) in Line.char_indices() {
		match Quote {
			Some(Open) => {
				match Escape {
					true => Escape = false,

					false => {
						match Ch {
							'\\' => Escape = true,

							_ if Ch == Open => Quote = None,

							_ => {},
						}
					},
				}
			},

			None => {
				match Ch {
					'"' | '\'' | '`' => Quote = Some(Ch),

					'{' | '(' | '[' => Depth += 1,

					'}' | ')' | ']' => Depth -= 1,

					';' if Depth <= 0 => {
						Out.push(&Line[Start..At]);

						Start = At + 1;
					},

					_ => {},
				}
			},
		}
	}

	Out.push(&Line[Start..]);

	Out
}

/// Evaluate one command/form segment.
fn Eval_One(
	Store:&Path,

	Trimmed:&str,

	Watched:&mut usize,
) -> Result<(), String> {

	if Trimmed.is_empty() {
		return Ok(());
	}

	let (Form, Rest) =
		match Trimmed.find(|Ch:char| Ch.is_whitespace() || Ch == '(') {
			Some(At) => (&Trimmed[..At], Trimmed[At..].trim()),

			None => (Trimmed, ""),
		};

	if Form == "?" {
		Help();

		return Ok(());
	}

	match crate::Console::Commands::Classify(Form) {
		Some(crate::Console::Commands::Form::Help) => Help(),

		Some(crate::Console::Commands::Form::Abilities) => Abilities(),

		Some(crate::Console::Commands::Form::Type) => Type(Store, Rest)?,

		Some(crate::Console::Commands::Form::Member) => Member(Store, Rest)?,

		Some(crate::Console::Commands::Form::Hole) => Hole(Store, Rest)?,

		Some(crate::Console::Commands::Form::Schema) => Schema(Store, Rest)?,

		Some(crate::Console::Commands::Form::Meaning) => Meaning(Store, Rest)?,

		Some(crate::Console::Commands::Form::Feature) => Feature(Store, Rest)?,

		Some(crate::Console::Commands::Form::When) => When(Store, Rest)?,

		Some(crate::Console::Commands::Form::Land) => Land(Store, Rest)?,

		Some(crate::Console::Commands::Form::Walk) => Walk(Store, Rest)?,

		Some(_) => {
			// Every other form is a Console command; dispatch uses the same
			// compile-time generated classification.
			let Words:Vec<&str> = Trimmed.split_whitespace().collect();

			crate::Console::Dispatch(Store, &Words, Watched)?;
		},

		None => {
			println!("code: unknown form `{Form}`; see `abilities`");
		},
	}

	Ok(())
}

/// Print the form list; the `?` shortcut for `abilities`.
fn Help() { Abilities(); }

/// Print every registered Console form with its class and help text.
pub(crate) fn Abilities() {

	println!("code mode: any command/form below; `;` chains them on one line:");

	for (Name, Class, Help) in crate::Console::Commands::FORMS {
		println!("  {Name:<14} {}  {Help}", Class.Name());
	}
}

/// Read the type schema rows from the store.
fn Rows(Store:&Path) -> Result<Vec<Store::Schema::Type>, String> {

	Store::Schema::Read(Store)
}

/// Find one schema declaration by exact name.
fn One(Store:&Path, Name:&str) -> Result<Option<Store::Schema::Type>, String> {

	let Rows = Rows(Store)?;

	let Exact = Rows.iter().find(|Each| Each.Name == Name).cloned();

	if Exact.is_some() {
		return Ok(Exact);
	}

	Ok(None)
}

/// Print one declaration with its members and holes, or search for a hole
/// when it is absent.
fn Type(Store:&Path, Rest:&str) -> Result<(), String> {

	let Name = Rest.trim();

	if Name.is_empty() {
		println!("usage: type <Name>");

		return Ok(());
	}

	match One(Store, Name)? {
		Some(Each) => {
			println!(
				"{} {} @ {}:{} side={} extends={} members={} holes={}",

				Each.Kind,

				Each.Name,

				Each.Module,

				Each.Line.unwrap_or(0),

				Each.Side,

				if Each.Extends.is_empty() {
					String::from("-")
				} else {
					Each.Extends.join(",")
				},

				Each.Members.len(),

				Each.Holes.len()
			);

			for Member in Each.Members.iter().take(24) {
				println!(
					"  {:<10} {:<24} {}",

					Member.Kind, Member.Name, Member.Signature
				);
			}

			if Each.Members.len() > 24 {
				println!("  ... {} more member(s)", Each.Members.len() - 24);
			}

			for Hole in Each.Holes.iter().take(12) {
				println!(
					"  hole       expected={} text={}",

					Hole.Expected, Hole.Text
				);
			}
		},

		None => Hole(Store, Name)?,
	}

	Ok(())
}

/// Print one member of a named type, or candidate members as a hole.
fn Member(Store:&Path, Rest:&str) -> Result<(), String> {

	let Some((Name, Wanted)) = Rest.split_once('.') else {
		println!("usage: member <Type>.<Name>");

		return Ok(());
	};

	let (Name, Wanted) = (Name.trim(), Wanted.trim());

	let Each = M!(Let_Some(One(Store, Name)?, Each, {
		println!("hole: type `{Name}` is not in the store");

		return Hole(Store, Name);
	}));

	match Each.Members.iter().find(|Member| Member.Name == Wanted) {
		Some(Member) => {
			println!(
				"{} {}.{} {:<10} {}",

				Each.Kind,

				Each.Name,

				Member.Name,

				Member.Kind,

				Member.Signature
			);

			return Ok(());
		},

		None => {},
	}

	let Candidates:Vec<&Store::Schema::Member> = Each
		.Members
		.iter()
		.filter(|Member| {
			Member.Name.to_lowercase().contains(&Wanted.to_lowercase())
		})
		.collect();

	if Candidates.is_empty() {
		println!(
			"hole: {} has no member `{Wanted}` (members: {})",

			Each.Name,

			Each.Members.len()
		);
	} else {
		println!("hole: {} has no member `{Wanted}`; candidates:", Each.Name);

		for Member in Candidates.iter().take(12) {
			println!(
				"  {:<10} {:<24} {}",

				Member.Kind, Member.Name, Member.Signature
			);
		}
	}

	Ok(())
}

/// Print declarations whose name contains the given prefix as hole candidates.
fn Hole(Store:&Path, Rest:&str) -> Result<(), String> {

	let Prefix = Rest.trim();

	if Prefix.is_empty() {
		println!("usage: hole <prefix>");

		return Ok(());
	}

	let Lower = Prefix.to_lowercase();

	let Rows = Rows(Store)?;

	let Hits:Vec<&Store::Schema::Type> = Rows
		.iter()
		.filter(|Each| Each.Name.to_lowercase().contains(&Lower))
		.collect();

	if Hits.is_empty() {
		println!("hole: no declaration matches `{Prefix}`");

		return Ok(());
	}

	println!("hole `{Prefix}?` → {} candidate(s)", Hits.len());

	for Each in Hits.iter().take(12) {
		println!(
			"  {:<10} {:<36} {}:{}",

			Each.Kind,

			Each.Name,

			Each.Module,

			Each.Line.unwrap_or(0)
		);
	}

	Ok(())
}

/// Print declarations whose name contains the given prefix, with their
/// address.
fn Schema(Store:&Path, Rest:&str) -> Result<(), String> {

	let Prefix = Rest.trim().to_lowercase();

	let Rows = Rows(Store)?;

	let Hits:Vec<&Store::Schema::Type> = Rows
		.iter()
		.filter(|Each| Each.Name.to_lowercase().contains(&Prefix))
		.collect();

	println!("{} declaration(s) matching `{}`", Hits.len(), Rest.trim());

	for Each in Hits.iter().take(20) {
		println!(
			"  {:<10} {:<36} {}:{}",

			Each.Kind,

			Each.Name,

			Each.Module,

			Each.Line.unwrap_or(0)
		);
	}

	Ok(())
}

/// Parse a TypeScript snippet and mark each item as known or a hole.
fn Meaning(Store:&Path, Rest:&str) -> Result<(), String> {

	let Snippet = Rest.trim();

	if Snippet.is_empty() {
		println!("usage: meaning <typescript snippet>");

		return Ok(());
	}

	match Syntactic::TypeScript::Fn(Snippet) {
		Ok(Summary) => {
			println!(
				"{} \\ {} byte(s) \\ {} item(s) \\ {} import(s)",

				Summary.Language,

				Summary.Bytes,

				Summary.Items.len(),

				Summary.Imports.len()
			);

			let Known_Rows = Rows(Store)?;

			for Item in &Summary.Items {
				let Known =
					Known_Rows.iter().find(|Each| Each.Name == Item.Name);

				match Known {
					Some(Each) => {
						println!(
							"  {:<8} {:<28} known: {} @ {}:{} ({} member(s))",

							Item.Kind,

							Item.Name,

							Each.Kind,

							Each.Module,

							Each.Line.unwrap_or(0),

							Each.Members.len()
						)
					},

					None => {
						println!(
							"  {:<8} {:<28} hole: not in the VSCode schema",

							Item.Kind, Item.Name
						)
					},
				}
			}

			for Import in &Summary.Imports {
				println!("  import {}", Import);
			}
		},

		Err(Why) => println!("code: snippet does not parse: {Why}"),
	}

	Ok(())
}

/// Propose a feature, element and rail for one declaration from the
/// capabilities and routes the store holds.
fn Feature(Store:&Path, Rest:&str) -> Result<(), String> {

	let Name = Rest.trim();

	if Name.is_empty() {
		println!("usage: feature <Name>");

		return Ok(());
	}

	let Each = M!(Let_Some(One(Store, Name)?, Each, {
		println!(
			"hole: `{Name}` is not in the schema; cannot propose a feature"
		);

		return Ok(());
	}));

	let Capabilities = M!(Store::Capability::Read(Store) |> Default);

	let Routes = M!(Store::Route::Read(Store) |> Default);

	let Capability = Capabilities
		.iter()
		.find(|One| {
			One.Id == Each.Name || One.Id.eq_ignore_ascii_case(&Each.Name)
		})
		.map(|One| One.Id.clone());

	let mut Owner:Option<String> = None;

	let Matching_Routes:Vec<String> = Routes
		.iter()
		.filter(|One| {
			One.Handler == Each.Name
				|| One.Command.ends_with(&Each.Name)

				|| One.Command.contains(&Each.Name)
		})
		.map(|One| {
			if Owner.is_none() && !One.Owner.is_empty() {
				Owner = Some(One.Owner.clone());
			}

			format!("Route/{}", One.Command)
		})
		.collect();

	let Element = match &Owner {
		Some(Each) => Each.as_str(),

		None => {
			match Each.Module.as_str() {
				Module if Module.starts_with("vs/workbench/api") => "Cocoon",

				Module if Module.starts_with("vs/workbench") => "Sky",

				Module if Module.starts_with("vs/code") => "Mountain",

				Module if Module.starts_with("vs/platform") => "Wind",

				_ => "unknown",
			}
		},
	};

	let mut Rails:Vec<String> = Vec::new();

	match &Capability {
		Some(One) => {
			Rails.push(format!("Capability/{One}"));
		},

		None => {},
	}

	Rails.extend(Matching_Routes);

	println!(
		"proposed feature: Id={} Element={} Capability={} \
		 Reducer=Rail::Reduce Macro={}/Macro Checks=Rails_Current Rails={}",
		Each.Name,

		Element,

		Capability.unwrap_or_else(|| String::from("hole")),

		Element,

		if Rails.is_empty() { String::from("hole") } else { Rails.join(",") }
	);

	if Rails.is_empty() {
		println!(
			"  hole: no capability or route names this declaration yet; \
			 derive the rail first"
		);
	}

	Ok(())
}

/// Our own syntax: `when("flag")` - resolve a rail flag to its capability, rail
/// and subscription.
fn When(Store:&Path, Rest:&str) -> Result<(), String> {

	let Raw = Rest.trim();

	let Flag = Raw
		.trim_start_matches("when")
		.trim()
		.trim_start_matches('(')
		.trim_end_matches(')')
		.trim()
		.trim_matches('"')
		.trim_matches('\'')
		.to_string();

	if Flag.is_empty() {
		println!("usage: when <flag>  (or when(\"flag\"))");

		return Ok(());
	}

	Resolve_Flag(Store, &Flag)
}

/// Resolve one rail flag to its capability, rail state and subscription.
fn Resolve_Flag(Store:&Path, Flag:&str) -> Result<(), String> {

	let Capabilities = M!(Store::Capability::Read(Store) |> Default);

	let Feature = Compositional::Cfg::Feature_From_Flag(Flag);

	let Capability = Capabilities
		.iter()
		.find(|Each| Each.Feature == Feature || Each.Id == Feature);

	let Subscriptions = M!(Store::Subscription::Read(Store) |> Default);

	let Subscribed = Subscriptions
		.iter()
		.any(|Each| Each.Consumer == "Cfg" && Each.Detail == Flag);

	let Rails = M!(Store::Rail::Read(Store) |> Default);

	match Capability {
		Some(One) => {
			let Rail = Rails
				.iter()
				.find(|Each| Each.Id == format!("Capability/{}", One.Id))
				.map(|Each| Each.State.clone())
				.unwrap_or_else(|| String::from("absent"));

			println!(
				"when(\"{Flag}\") → capability={} provided_by={} compiled={} \
				 rail={} subscribed={}",
				One.Id, One.Provided_By, One.Compiled, Rail, Subscribed
			);
		},

		None => {
			println!(
				"hole: `{Flag}` names no capability \
				 (subscribed={Subscribed}); known flags: {}",
				Capabilities
					.iter()
					.map(|Each| {
						Compositional::Cfg::Capability_Name(&Each.Feature)
					})
					.collect::<Vec<_>>()
					.join(", ")
			)
		},
	}

	Ok(())
}

/// Our own syntax: a Rust snippet read by `Syntactic::Rust`; every
/// `when("...")` resolved.
fn Land(Store:&Path, Rest:&str) -> Result<(), String> {

	let Snippet = Rest.trim();

	if Snippet.is_empty() {
		println!("usage: land <rust snippet>");

		return Ok(());
	}

	match Syntactic::Rust::Fn(Snippet) {
		Ok(Summary) => {
			println!(
				"{} \\ {} byte(s) \\ {} item(s) \\ {} import(s)",

				Summary.Language,

				Summary.Bytes,

				Summary.Items.len(),

				Summary.Imports.len()
			);

			for Item in &Summary.Items {
				println!("  {:<8} {}", Item.Kind, Item.Name);
			}

			for Import in &Summary.Imports {
				println!("  use {}", Import);
			}
		},

		Err(Why) => println!("code: snippet does not parse: {Why}"),
	}

	// Every `when("flag")` in the snippet is our rail syntax; resolve each.
	let Mut = Snippet.to_string();

	let mut From = 0;

	while let Some(At) = Mut[From..].find("when(\"") {
		let Start = From + At + 6;

		match Mut[Start..].find('"') {
			Some(End) => {
				let Flag = &Mut[Start..Start + End];

				Resolve_Flag(Store, Flag)?;

				From = Start + End + 1;
			},

			None => {
				break;
			},
		}
	}

	Ok(())
}

/// Walk the meaning graph: from a declaration, follow its extends and the type
/// names its member signatures mention, up to depth 2, naming every unresolved
/// reference as a hole.
fn Walk(Store:&Path, Rest:&str) -> Result<(), String> {

	let Start = Rest.trim();

	if Start.is_empty() {
		println!("usage: walk <Name>");

		return Ok(());
	}

	let Rows = Rows(Store)?;

	let Root =
		M!(Let_Some(Rows.iter().find(|Each| Each.Name == Start), Root, {
			println!("hole: `{Start}` is not in the schema");

			return Hole(Store, Start);
		}));

	use std::collections::VecDeque;

	use bbtree::unsync::BBTreeSet;

	let Known:BBTreeMap<&str, &Store::Schema::Type> =
		Rows.iter().map(|Each| (Each.Name.as_str(), Each)).collect();

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	let mut Edges:Vec<(String, String, String)> = Vec::new();

	let mut Holes:BBTreeSet<String> = BBTreeSet::new();

	let mut Queue:VecDeque<(String, u8)> = VecDeque::new();

	Seen.insert(Root.Name.clone());

	Queue.push_back((Root.Name.clone(), 0));

	while let Some((Name, Depth)) = Queue.pop_front() {
		if Depth >= 2 || Edges.len() >= 60 {
			continue;
		}

		let One = M!(Let_Some(Known.get(Name.as_str()), One, {
			continue;
		}));

		let mut Texts:Vec<(String, String)> = One
			.Extends
			.iter()
			.map(|Each| (String::from("extends"), Each.clone()))
			.collect();

		for Member in &One.Members {
			Texts.push((Member.Name.clone(), Member.Signature.clone()));
		}

		for (Via, Text) in Texts {
			for Token in Identifiers(&Text) {
				if Token == Name {
					continue;
				}

				match Known.get(Token.as_str()) {
					Some(Target) => {
						let Edge = format!(
							"{} → {} ({} {})",

							Name, Token, Target.Kind, Via
						);

						if !Edges.iter().any(|Each| Each.0 == Edge) {
							Edges.push((Edge, Name.clone(), Token.to_string()));
						}

						if Seen.insert(Token.to_string()) {
							Queue.push_back((Token.to_string(), Depth + 1));
						}
					},

					None => {
						if Token
							.chars()
							.next()
							.map(|Ch| Ch.is_uppercase())
							.unwrap_or(false)

							&& Token.len() > 2
							&& !Holes.contains(&Token)

						{
							Holes.insert(Token);
						}
					},
				}
			}
		}
	}

	println!(
		"walk {} → {} node(s), {} edge(s), {} unresolved name(s)",

		Root.Name,

		Seen.len(),

		Edges.len(),

		Holes.len()
	);

	for Edge in Edges.iter().take(40) {
		println!("  {}", Edge.0);
	}

	if Edges.len() > 40 {
		println!("  ... {} more edge(s)", Edges.len() - 40);
	}

	if !Holes.is_empty() {
		println!(
			"  holes (referenced, not in schema): {}",

			Holes.iter().take(12).cloned().collect::<Vec<_>>().join(", ")
		);
	}

	Ok(())
}

/// Identifier tokens of a signature or heritage text.
fn Identifiers(Text:&str) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	let mut Current = String::new();

	for Ch in Text.chars() {
		if Ch.is_alphanumeric() || Ch == '_' || Ch == '$' {
			Current.push(Ch);
		} else if !Current.is_empty() {
			Out.push(std::mem::take(&mut Current));
		}
	}

	if !Current.is_empty() {
		Out.push(Current);
	}

	Out
}
