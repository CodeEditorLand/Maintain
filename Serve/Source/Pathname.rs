//! # Serve::Pathname: the request pathname and its extension test
//!
//! ## Contract
//!
//! - `Fn(Target) -> Option<String>`: extracts the URL pathname from one HTTP
//!   request target with `new URL(Target, "http://localhost").pathname`
//!   semantics: strips scheme and authority for absolute targets, drops query
//!   and fragment, treats `\` as `/`, normalizes dot segments and returns `/`
//!   for an empty path. `None` means the target cannot form a URL (400).
//! - `Find_Extension(Pathname) -> Option<&str>` and `Has_Extension(Pathname) ->
//!   bool`: the final extension with `path.extname` semantics on the encoded
//!   pathname (dotfiles and `.`/`..` segments have no extension; a trailing dot
//!   is the extension `.`).
//!
//! ## Limits
//!
//! - Does not percent-encode raw non-ASCII bytes or decode escapes; `MapPath`
//!   owns decoding, and the HTTP request line supplies the target text.
//! - Dot-segment normalization is literal: a percent-encoded dot segment is
//!   normalized after `MapPath` decodes it, and `Resolve` still enforces the
//!   base boundary.

/// Extract the pathname from one HTTP request target.
pub fn Fn(Target: &str) -> Option<String> {

	let Target = Target.trim_matches(|Each: char| Each <= ' ');

	if Target.is_empty() {
		return Some(String::from("/"));
	}

	let mut Rest: &str = Target;

	if let Some(Index) = Find_Scheme_End(Target) {
		let After = &Target[Index..];

		Rest = match After.strip_prefix("//") {
			Some(After) => {
				match After.find(['/', '?', '#']) {
					Some(At) => &After[At..],

					None => "/",
				}
			},

			None => After,
		};
	} else if let Some(After) = Target.strip_prefix("//") {
		Rest = match After.find(['/', '?', '#']) {
			Some(At) => &After[At..],

			None => "/",
		};
	}

	let Path = match Rest.find(['?', '#']) {
		Some(At) => &Rest[..At],

		None => Rest,
	};

	if Path.is_empty() {
		return Some(String::from("/"));
	}

	let Path = Path.replace('\\', "/");

	let Path = match Path.starts_with('/') {
		true => Path,

		false => format!("/{Path}"),
	};

	Some(Normalize(&Path))
}

/// The final extension of a pathname, with `path.extname` semantics.
pub fn Find_Extension(Pathname: &str) -> Option<&str> {

	let Segment = match Pathname.rfind('/') {
		Some(At) => &Pathname[At + 1..],

		None => Pathname,
	};

	if Segment.is_empty() || Segment == "." || Segment == ".." {
		return None;
	}

	let Dot = Segment.rfind('.')?;

	if Dot == 0 {
		return None;
	}

	Some(&Segment[Dot..])
}

/// Whether a pathname has a final extension.
pub fn Has_Extension(Pathname: &str) -> bool {

	Find_Extension(Pathname).is_some()
}

fn Find_Scheme_End(Text: &str) -> Option<usize> {

	let Bytes = Text.as_bytes();

	if Bytes.is_empty() || !Bytes[0].is_ascii_alphabetic() {
		return None;
	}

	let mut Index = 1;

	while Index < Bytes.len() {
		let Byte = Bytes[Index];

		if Byte == b':' {
			return Some(Index + 1);
		}

		if Byte.is_ascii_alphanumeric()

			|| Byte == b'+'
			|| Byte == b'-'
			|| Byte == b'.'
		{
			Index += 1;
		} else {
			return None;
		}
	}

	None
}

fn Normalize(Path: &str) -> String {

	let mut Input = Path;

	let mut Output = String::new();

	while !Input.is_empty() {
		if let Some(Rest) = Input.strip_prefix("../") {
			Input = Rest;
		} else if let Some(Rest) = Input.strip_prefix("./") {
			Input = Rest;
		} else if Input.starts_with("/./") {
			Input = &Input[2..];
		} else if Input == "/." {
			Input = "/";
		} else if Input.starts_with("/../") {
			Input = &Input[3..];

			Remove_Last(&mut Output);
		} else if Input == "/.." {
			Input = "/";

			Remove_Last(&mut Output);
		} else if Input == "." || Input == ".." {
			Input = "";
		} else {
			let Start = match Input.starts_with('/') {
				true => 1,

				false => 0,
			};

			let End = match Input[Start..].find('/') {
				Some(At) => Start + At,

				None => Input.len(),
			};

			Output.push_str(&Input[..End]);

			Input = &Input[End..];
		}
	}

	match Output.is_empty() {
		true => String::from("/"),

		false => Output,
	}
}

fn Remove_Last(Output: &mut String) {

	match Output.rfind('/') {
		Some(At) => Output.truncate(At),

		None => Output.clear(),
	}
}
