//=============================================================================//
// File Path: Element/Maintain/Source/Function/Manifest/Cargo.rs
//=============================================================================//
// Module: Cargo
//
// Brief Description: Scan and rewrite the entries of a `Cargo.toml`.
//
// WHY THIS EXISTS:
// ================
//
// A `Cargo.toml` in this tree is hand-kept: comments explain why a crate is
// pinned, keys sit in the order a person chose, and an inline table often
// spans several lines so the features list stays readable. Re-serialising
// the document would lose all of that. So the file is read as lines, the
// scanner remembers which line a version sits on, and a write replaces the
// one quoted token on that line. Everything else in the file survives
// unchanged, which is what makes a version bump reviewable.
//
// The scanner is deliberately shallow. It tracks `[section]` headers and
// recognises the two spellings a dependency uses, and nothing else: a
// table it does not understand is skipped, not interpreted.
//
// WHAT IT REFUSES:
// ================
//
// - A TOML round-trip: the document is never parsed as a whole, so nothing
//   can be reordered or reformatted.
// - A continuation line: while an inline table is still open, no line is
//   read as a declaration, so a `version = "..."` inside a multi-line table
//   is never mistaken for a dependency of that name.
// - A guessed line: a version that sits on a continuation line of a
//   multi-line table is refused, because the recorded line does not hold
//   the token the write would replace.
// - A blind write: the file is written only when the text actually
//   changed, so a pass that decided nothing leaves the tree untouched.
//=============================================================================//

use std::{fs, path::Path};

use crate::Interface::{
	Error::{Error, Result},
	Manifest::{CargoEntry::CargoEntry, CargoFile::CargoFile},
};

/// The section headers whose entries are dependency declarations.
const Sections:[&str; 5] = [
	"workspace.dependencies",
	"dependencies",
	"dev-dependencies",
	"build-dependencies",
	"patch.crates-io",
];

/// Read one `Cargo.toml` into its lines and the entries they declare.
pub fn Read(At:&Path) -> Result<CargoFile> {
	let Text = fs::read_to_string(At).map_err(|Cause| {
		Error::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	let Lines:Vec<String> =
		Text.split('\n').map(|Line| Line.to_string()).collect();

	let mut Entries:Vec<CargoEntry> = Vec::new();
	let mut Section = String::new();
	let mut Open = 0i32;

	for (Index, Line) in Lines.iter().enumerate() {
		let Trimmed = Line.trim();

		if Open > 0 {
			Open = (Open + Braces(Trimmed)).max(0);

			continue;
		}

		match Header(Trimmed) {
			Some(Name) => {
				Section = Name;

				continue;
			}

			None => {}
		}

		if !Dependency(&Section) || Trimmed.starts_with('#') {
			continue;
		}

		let Some((Name, Rest)) = Split(Trimmed) else {
			continue;
		};

		match Value(Rest) {
			Some((Version, Exact)) => Entries.push(CargoEntry {
				Name: Name.to_string(),
				Section: Section.clone(),
				Version: Some(Version),
				Exact,
				Line: Index,
			}),

			None => {}
		}

		Open = Braces(Rest).max(0);
	}

	Ok(CargoFile {
		Path: At.to_path_buf(),
		Lines,
		Entries,
	})
}

/// The text the file holds as its lines stand now.
///
/// A caller captures this before it edits, then hands it back to `Write`,
/// which is how a write that changed nothing is recognised.
pub fn Text(File:&CargoFile) -> String { File.Lines.join("\n") }

/// Write one version into one entry, or refuse when the line disagrees.
pub fn SetVersion(
	File:&mut CargoFile,
	Entry:&CargoEntry,
	Version:&str,
	Exact:bool,
) -> bool {
	let Some(Current) = Entry.Version.as_deref() else {
		return false;
	};

	let Desired = match Exact || Entry.Exact {
		true => format!("={}", Version),
		false => Version.to_string(),
	};

	let Some(Line) = File.Lines.get_mut(Entry.Line) else {
		return false;
	};

	let Quoted = format!("\"{}\"", Current);

	let Some(At) = Line.find(&Quoted) else {
		return false;
	};

	Line.replace_range(At..At + Quoted.len(), &format!("\"{}\"", Desired));

	true
}

/// Write the file back, and report whether the text changed.
pub fn Write(File:&CargoFile, Original:&str) -> Result<bool> {
	let Next = Text(File);

	if Next == Original {
		return Ok(false);
	}

	fs::write(&File.Path, Next).map_err(|Cause| {
		Error::Manifest(format!("{}: {}", File.Path.display(), Cause))
	})?;

	Ok(true)
}

/// The section name a `[header]` line declares.
fn Header(Line:&str) -> Option<String> {
	let Inner = Line.strip_prefix('[')?.strip_suffix(']')?;

	if Inner.is_empty() || Inner.contains('[') || Inner.contains(']') {
		return None;
	}

	Some(Inner.trim().to_string())
}

/// Whether entries under `Section` are dependency declarations.
fn Dependency(Section:&str) -> bool {
	Sections.contains(&Section)
		|| Section.starts_with("target.")
		|| Section.ends_with(".dependencies")
		|| Section.ends_with(".dev-dependencies")
		|| Section.ends_with(".build-dependencies")
}

/// The inline tables a line opens and does not close.
///
/// Braces inside a quoted string do not count, and neither does an escaped
/// quote, so a feature name carrying either cannot be mistaken for the end
/// of the table that declares it.
fn Braces(Line:&str) -> i32 {
	let mut Depth = 0i32;
	let mut Quoted = false;
	let mut Escaped = false;

	for Each in Line.chars() {
		if Escaped {
			Escaped = false;

			continue;
		}

		match Each {
			'\\' => {
				if Quoted {
					Escaped = true;
				}
			}

			'"' => Quoted = !Quoted,

			'{' => {
				if !Quoted {
					Depth += 1;
				}
			}

			'}' => {
				if !Quoted {
					Depth -= 1;
				}
			}

			_ => {}
		}
	}

	Depth
}

/// Split a `key = value` line at its first `=`.
fn Split(Line:&str) -> Option<(&str, &str)> {
	let At = Line.find('=')?;

	let Name = Line[..At].trim_end();
	let Rest = Line[At + 1..].trim_start();

	match Key(Name) {
		true => Some((Name, Rest)),
		false => None,
	}
}

/// Whether `Name` is a dependency key rather than prose or a header.
fn Key(Name:&str) -> bool {
	!Name.is_empty()
		&& Name.chars().all(|Each| {
			Each.is_ascii_alphanumeric()
				|| Each == '_'
				|| Each == '.'
				|| Each == '-'
		})
}

/// The version a declaration's value names, and whether it is pinned.
fn Value(Rest:&str) -> Option<(String, bool)> {
	let Version = match Rest.chars().next() {
		Some('"') => Quoted(Rest),

		Some('{') => Inline(Rest),

		_ => None,
	};

	let Some(Version) = Version else {
		return None;
	};

	let Exact = Version.starts_with('=');

	Some((Version, Exact))
}

/// The version a bare string value holds.
fn Quoted(Rest:&str) -> Option<String> {
	let Body = Rest.strip_prefix('"')?;

	let End = Body.find('"')?;

	Some(Body[..End].to_string())
}

/// The version an inline table names, if it names one.
fn Inline(Rest:&str) -> Option<String> {
	let At = Rest.find("version")?;

	let Tail = Rest[At + "version".len()..].trim_start();

	let Tail = Tail.strip_prefix('=')?.trim_start();

	let Tail = Tail.strip_prefix('"')?;

	let End = Tail.find('"')?;

	Some(Tail[..End].to_string())
}
