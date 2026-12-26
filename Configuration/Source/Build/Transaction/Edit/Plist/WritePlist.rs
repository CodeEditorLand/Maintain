//! # Build::Transaction::Edit::Plist::WritePlist: Serialise the plist as XML and write it when the bytes differ.

/// Serialise the plist as XML and write it when the bytes differ.
pub(crate) fn Fn(File:&Path, Root:&Value) -> Result<bool, Enum> {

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

	// Compare the bytes before replacing the file.
	let Existing = fs::read(File).ok();

	match Existing.as_ref() == Some(&Buffer) {
		true => {
			return Ok(false);
		},

		false => {},
	}

	fs::write(File, &Buffer)?;

	Ok(true)
}

use std::{fs, path::Path};

use bbtree::unsync::BBTreeMap;

use plist::{Dictionary, Value, XmlWriteOptions};

use Evidential::Record::Word::Enum::Enum as Word;

use crate::{
	Build::{
		Contract::Error::Enum,
		Transaction::Edit::Plist::BuildEnvironmentDict::Fn as BuildEnvironmentDict,
	},
	Runtime::Report,
};

use self::Fn as WritePlist;
