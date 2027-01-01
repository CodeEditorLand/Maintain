//! # WorkspaceTopology::Splice: section splicing for owned manifest members
//!
//! ## Contract
//!
//! - `Find_Member(Text, Path)`: locate the byte span of the value of one nested
//!   JSON object member (`["exports"]`, `["compilerOptions", "paths"]`,
//!   `["dependencies", "name"]`) without reserialising the document, so
//!   external entries, key order and authored formatting stay byte-identical.
//! - `Replace_Member` / `Insert_Member`: replace one existing member value or
//!   insert one member into an existing object.
//! - `Extract_Block` / `Replace_Block`: read or replace the interior of a
//!   generated source-alias block delimited by the `Contract` line markers.
//! - `Relative_Path(From_Directory, Target)`: POSIX relative path used by the
//!   source-alias renderer.
//!
//! ## Limits
//!
//! - The JSON locator is a value walker, not a parser: callers validate the
//!   document with `serde_json` first and compare parsed values for drift. Only
//!   object members are located; arrays and scalar roots are refused.
//! - Inserts only into an existing non-empty or empty object member; a missing
//!   parent object is an error, never created silently.

/// POSIX relative path from one workspace directory to another target.
pub fn Relative_Path(From_Directory: &str, Target: &str) -> String {

	let From: Vec<&str> = From_Directory
		.split('/')
		.filter(|Each| !Each.is_empty() && *Each != ".")
		.collect();

	let To: Vec<&str> = Target
		.split('/')
		.filter(|Each| !Each.is_empty() && *Each != ".")
		.collect();

	let mut Common = 0usize;

	while Common < From.len() && Common < To.len() && From[Common] == To[Common]
	{
		Common += 1;
	}

	let mut Parts: Vec<&str> = Vec::new();

	for _ in Common..From.len() {
		Parts.push("..");
	}

	for Each in &To[Common..] {
		Parts.push(Each);
	}

	Parts.join("/")
}

/// Locate the byte span of one nested JSON object member value.
pub fn Find_Member(
	Text: &str,

	Path: &[&str],
) -> Result<Option<(usize, usize)>, String> {

	if Path.is_empty() {
		return Err(String::from(
			"workspace topology splice: empty member path",
		));
	}

	let Bytes = Text.as_bytes();

	let Root = Skip_Whitespace(Bytes, 0);

	if Root >= Bytes.len() || Bytes[Root] != b'{' {
		return Err(String::from(
			"workspace topology splice: JSON root is not an object",
		));
	}

	Find_In_Object(Text, Bytes, Root, Path)
}

/// Replace one existing JSON object member value with rendered text.
pub fn Replace_Member(
	Text: &str,

	Path: &[&str],

	Value_Text: &str,
) -> Result<String, String> {

	match Find_Member(Text, Path)? {
		Some((Start, End)) => {
			let mut Out = String::with_capacity(
				Text.len() - (End - Start) + Value_Text.len(),
			);

			Out.push_str(&Text[..Start]);

			Out.push_str(Value_Text);

			Out.push_str(&Text[End..]);

			Ok(Out)
		},

		None => {
			Err(format!(
				"workspace topology splice: JSON member `{}` not found",

				Path.join(".")
			))
		},
	}
}

/// Insert one member into an existing JSON object member.
pub fn Insert_Member(
	Text: &str,

	Object_Path: &[&str],

	Key: &str,

	Value_Text: &str,

	Indent: usize,
) -> Result<String, String> {

	let Bytes = Text.as_bytes();

	let (Start, End) = if Object_Path.is_empty() {
		let Root = Skip_Whitespace(Bytes, 0);

		if Root >= Bytes.len() || Bytes[Root] != b'{' {
			return Err(String::from(
				"workspace topology splice: JSON root is not an object",
			));
		}

		(Root, Skip_Value(Bytes, Root)?)
	} else {
		match Find_Member(Text, Object_Path)? {
			Some(Span) => Span,

			None => {
				return Err(format!(
					"workspace topology splice: parent object `{}` not found",

					Object_Path.join(".")
				));
			},
		}
	};

	if Start >= End || Bytes[Start] != b'{' {
		return Err(format!(
			"workspace topology splice: parent `{}` is not an object",

			Object_Path.join(".")
		));
	}

	let Close = End - 1;

	let Prefix = &Text[..Close];

	let Trimmed_Len = Prefix.trim_end().len();

	let Last = Prefix[..Trimmed_Len].as_bytes().last().copied();

	let Indent_Text = "\t".repeat(Indent);

	let Key_JSON = serde_json::to_string(Key)
		.map_err(|Why| format!("workspace topology splice: {Why}"))?;

	let Insertion = if Last == Some(b'{') {
		format!("\n{Indent_Text}{Key_JSON}: {Value_Text}")
	} else {
		format!(",\n{Indent_Text}{Key_JSON}: {Value_Text}")
	};

	Ok(format!("{}{Insertion}{}", &Text[..Trimmed_Len], &Text[Trimmed_Len..]))
}

/// Read the interior of a marked generated block, or `None` when absent.
pub fn Extract_Block(
	Text: &str,

	Begin: &str,

	End: &str,
) -> Result<Option<String>, String> {

	match Block_Span(Text, Begin, End)? {
		Some((Start, Stop)) => Ok(Some(Text[Start..Stop].to_string())),

		None => Ok(None),
	}
}

/// Replace the interior of a marked generated block, or `None` when absent.
pub fn Replace_Block(
	Text: &str,

	Begin: &str,

	End: &str,

	Block: &str,
) -> Result<Option<String>, String> {

	match Block_Span(Text, Begin, End)? {
		Some((Start, Stop)) => {
			let mut Out = String::with_capacity(
				Text.len() - (Stop - Start) + Block.len(),
			);

			Out.push_str(&Text[..Start]);

			Out.push_str(Block);

			Out.push_str(&Text[Stop..]);

			Ok(Some(Out))
		},

		None => Ok(None),
	}
}

fn Block_Span(
	Text: &str,

	Begin: &str,

	End: &str,
) -> Result<Option<(usize, usize)>, String> {

	let mut Start: Option<usize> = None;

	let mut Offset = 0usize;

	for Line in Text.split_inclusive('\n') {
		if let Some(Opened) = Start {
			if Line.contains(End) {
				return Ok(Some((Opened, Offset)));
			}
		} else if Line.contains(Begin) {
			Start = Some(Offset + Line.len());
		}

		Offset += Line.len();
	}

	if Start.is_some() {
		return Err(format!(
			"workspace topology splice: `{Begin}` has no `{End}` marker"
		));
	}

	Ok(None)
}

fn Find_In_Object(
	Text: &str,

	Bytes: &[u8],

	Object_Start: usize,

	Path: &[&str],
) -> Result<Option<(usize, usize)>, String> {

	let mut Index = Object_Start + 1;

	loop {
		Index = Skip_Whitespace(Bytes, Index);

		if Index >= Bytes.len() {
			return Err(String::from(
				"workspace topology splice: unterminated JSON object",
			));
		}

		if Bytes[Index] == b'}' {
			return Ok(None);
		}

		if Bytes[Index] != b'"' {
			return Err(String::from(
				"workspace topology splice: expected JSON object key",
			));
		}

		let Key_End = Skip_String(Bytes, Index)?;

		let Key: String = serde_json::from_str(&Text[Index..Key_End])
			.map_err(|Why| format!("workspace topology splice: {Why}"))?;

		Index = Skip_Whitespace(Bytes, Key_End);

		if Index >= Bytes.len() || Bytes[Index] != b':' {
			return Err(String::from(
				"workspace topology splice: expected `:` after JSON key",
			));
		}

		Index += 1;

		let Value_Start = Skip_Whitespace(Bytes, Index);

		let Value_End = Skip_Value(Bytes, Value_Start)?;

		if Key == Path[0] {
			if Path.len() == 1 {
				return Ok(Some((Value_Start, Value_End)));
			}

			if Value_Start >= Bytes.len() || Bytes[Value_Start] != b'{' {
				return Ok(None);
			}

			return Find_In_Object(Text, Bytes, Value_Start, &Path[1..]);
		}

		Index = Skip_Whitespace(Bytes, Value_End);

		if Index < Bytes.len() && Bytes[Index] == b',' {
			Index += 1;

			continue;
		}

		if Index < Bytes.len() && Bytes[Index] == b'}' {
			return Ok(None);
		}

		return Err(String::from(
			"workspace topology splice: expected `,` or `}` in JSON object",
		));
	}
}

fn Skip_Whitespace(Bytes: &[u8], mut Index: usize) -> usize {

	while Index < Bytes.len()

		&& matches!(Bytes[Index], b' ' | b'\t' | b'\n' | b'\r')

	{
		Index += 1;
	}

	Index
}

fn Skip_String(Bytes: &[u8], Start: usize) -> Result<usize, String> {

	let mut Index = Start + 1;

	while Index < Bytes.len() {
		match Bytes[Index] {
			b'\\' => Index += 2,

			b'"' => return Ok(Index + 1),

			_ => Index += 1,
		}
	}

	Err(String::from("workspace topology splice: unterminated JSON string"))
}

fn Skip_Value(Bytes: &[u8], Start: usize) -> Result<usize, String> {

	let Start = Skip_Whitespace(Bytes, Start);

	if Start >= Bytes.len() {
		return Err(String::from(
			"workspace topology splice: unexpected end of JSON",
		));
	}

	match Bytes[Start] {
		b'"' => Skip_String(Bytes, Start),

		b'{' | b'[' => {
			let Open = Bytes[Start];

			let Close = if Open == b'{' { b'}' } else { b']' };

			let mut Index = Start + 1;

			loop {
				Index = Skip_Whitespace(Bytes, Index);

				if Index >= Bytes.len() {
					return Err(String::from(
						"workspace topology splice: unterminated JSON container",
					));
				}

				if Bytes[Index] == Close {
					return Ok(Index + 1);
				}

				if Open == b'{' {
					if Bytes[Index] != b'"' {
						return Err(String::from(
							"workspace topology splice: expected JSON object key",
						));
					}

					Index = Skip_String(Bytes, Index)?;

					Index = Skip_Whitespace(Bytes, Index);

					if Index >= Bytes.len() || Bytes[Index] != b':' {
						return Err(String::from(
							"workspace topology splice: expected `:` after JSON key",
						));
					}

					Index += 1;
				}

				Index = Skip_Value(Bytes, Index)?;

				Index = Skip_Whitespace(Bytes, Index);

				if Index < Bytes.len() && Bytes[Index] == b',' {
					Index += 1;

					continue;
				}

				if Index < Bytes.len() && Bytes[Index] == Close {
					return Ok(Index + 1);
				}

				return Err(String::from(
					"workspace topology splice: expected `,` or closing bracket",
				));
			}
		},

		_ => {
			let mut Index = Start;

			while Index < Bytes.len()

				&& !matches!(
					Bytes[Index],

					b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r'
				) {
				Index += 1;
			}

			if Index == Start {
				return Err(String::from(
					"workspace topology splice: empty JSON value",
				));
			}

			Ok(Index)
		},
	}
}
