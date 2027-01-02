//! # Build::Transaction::Edit::Plist::WritePlist: Serialise the plist as XML and write it when the bytes differ.

/// Serialise the plist as XML and write it when the bytes differ.
pub(crate) fn Fn(File: &Path, Root: &Value) -> Result<bool, BuildError> {
	// Tab indentation matches the hand-written template's style.
	let Options = XmlWriteOptions::default().indent(b'\t', 1);

	let mut Buffer = Vec::new();

	plist::to_writer_xml_with_options(&mut Buffer, &Root, &Options)?;

	// The writer adds no trailing newline; the template has one.
	match Buffer.ends_with(b"\n") {
		true => {},

		false => {
			Buffer.push(b'\n');
		},
	}

	// Publish atomically through the shared file owner; identical bytes are
	// left untouched.
	let Written = Hosted::File::Writes::WriteChangedBytes::Fn(File, &Buffer)
		.map_err(std::io::Error::other)?;

	if Written {
		let _ = Hosted::Scan::Cache::Invalidate_Any(File);
	}

	Ok(Written)
}

use std::path::Path;

use plist::{Value, XmlWriteOptions};
use ::BuildError::BuildError;

use self::Fn as WritePlist;
