//! # CodegenSync::Sync::Registry::Carrier::Text: literal, splice and provenance helpers
//!
//! ## Contract
//!
//! - `Splice(Path, Text, Marker, Head, End, Rows) -> Type<String>`: find the
//!   generated marker line, optionally the rows head after it and the end
//!   marker line, then replace only the bytes between the rows head and the
//!   end marker with `Rows`; refuse a missing marker, head or end naming
//!   `Path`.
//! - `Stamp(Text, Producer) -> String`: prepend the one producer banner after
//!   any leading `//!` module docs unless one of the first 64 lines already
//!   carries a banner for `Producer`; idempotent.
//! - `Literal(Text) -> String`: quote one Rust string literal through
//!   `Hosted::Code::Literal::Fn`.
//! - `MUST` keep every authored byte outside the replaced rows untouched.
//!
//! ## Limits
//!
//! - Splices only rows laid out as `\n<End>` inside one marker-delimited
//!   region; it never rewrites the shell or re-indents rows.

/// Replace the generated rows between the marker/head and the end marker.
///
/// # Errors
///
/// Returns `Enum::Manifest` naming `Path` when the marker, the rows head or
/// the end marker is missing.
pub fn Splice(
	Path: &str,

	Text: &str,

	Marker: &str,

	Head: &str,

	End: &str,

	Rows: &str,
) -> ErrorResultType<String> {
	let Marker_At = Text.find(Marker).ok_or_else(|| {
		RuntimeErrorEnum::Manifest(format!(
			"carrier: {Path}: missing generated row marker"
		))
	})?;

	let Marker_End = Marker_At + Marker.len();

	let After = match Text[Marker_End..].find('\n') {
		Some(Offset) => Marker_End + Offset + 1,

		None => Text.len(),
	};

	let Rows_Start = match Head.is_empty() {
		true => After,

		false => Text[After..]
			.find(Head)
			.map(|Offset| After + Offset + Head.len())
			.ok_or_else(|| {
				RuntimeErrorEnum::Manifest(format!(
					"carrier: {Path}: missing generated rows head"
				))
			})?,
	};

	let Terminator = format!("\n{End}");

	let End_At = Text[Rows_Start..]
		.find(Terminator.as_str())
		.map(|Offset| Rows_Start + Offset + 1)
		.ok_or_else(|| {
			RuntimeErrorEnum::Manifest(format!(
				"carrier: {Path}: missing generated rows end"
			))
		})?;

	let mut Out = String::with_capacity(Text.len() + Rows.len());

	Out.push_str(&Text[..Rows_Start]);

	Out.push_str(Rows);

	Out.push_str(&Text[End_At..]);

	Ok(Out)
}

/// Quote one Rust string literal through the shared Hosted literal owner.
pub fn Literal(Text: &str) -> String {
	Hosted::Code::Literal::Fn(Text)
}

/// Prepend the producer banner once after the leading `//!` module docs.
pub fn Stamp(Text: &str, Producer: &str) -> String {
	if Text
		.lines()
		.take(64)
		.any(|Line| Hosted::Provenance::Match::Fn(Line, Producer, None))
	{
		return Text.to_string();
	}

	let Banner = Hosted::Provenance::Line::Fn(Producer);

	let mut Offset = 0usize;

	for Line in Text.split_inclusive('\n') {
		if !Line.starts_with("//!") {
			break;
		}

		Offset += Line.len();
	}

	let mut Insert = String::with_capacity(Banner.len() + 2);

	if Offset > 0 && !Text[..Offset].ends_with('\n') {
		Insert.push('\n');
	}

	Insert.push_str(&Banner);

	Insert.push('\n');

	let mut Out = String::with_capacity(Text.len() + Insert.len());

	Out.push_str(&Text[..Offset]);

	Out.push_str(&Insert);

	Out.push_str(&Text[Offset..]);

	Out
}

use ::Generator::Runtime::Error::{
	Result::ErrorResultType, RuntimeErrorEnum,
};
