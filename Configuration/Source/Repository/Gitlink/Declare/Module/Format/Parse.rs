//! # Repository::Gitlink::Declare::Module::Format::Parse: Read a `.gitmodules` file into its comments and sections.

/// Read a `.gitmodules` file into its comments and sections.
///
/// # Errors
///
/// Returns `Enum::Manifest` for an unterminated section, a line outside a
/// section, or a line that is not a `key = value` pair.
pub(crate) fn Fn(Text:&str) -> Type<super::super::Model::Document::Struct> {
	let mut Out = super::super::Model::Document::Struct {
		Prelude:Vec::new(),

		Sections:Vec::new(),
	};

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		if Trimmed.is_empty() {
			continue;
		}

		if Trimmed.starts_with('#') || Trimmed.starts_with(';') {
			match Out.Sections.last_mut() {
				Some(Current) => Current.Comments.push(Trimmed.to_string()),

				None => Out.Prelude.push(Trimmed.to_string()),
			}

			continue;
		}

		match Trimmed.strip_prefix("[submodule \"") {
			Some(Rest) => {
				let Name = match Rest.strip_suffix("\"]") {
					Some(Found) => Found.to_string(),

					None => {
						return Err(Enum::Manifest(format!(
							"gitmodules: unterminated section '{}'",
							Trimmed
						)));
					},
				};

				Out.Sections.push(super::super::Model::Section::Struct {
					Comments:Vec::new(),

					Keys:Vec::new(),

					Name,
				});

				continue;
			},

			None => {},
		}

		let Current = M!(Let_Some(Out.Sections.last_mut(), Current, {
			return Err(Enum::Manifest(format!(
				"gitmodules: '{}' outside a section",
				Trimmed
			)));
		}));

		let (Key, Value) = match Trimmed.split_once('=') {
			Some((Key, Value)) => {
				(Key.trim().to_string(), Value.trim().to_string())
			},

			None => {
				return Err(Enum::Manifest(format!(
					"gitmodules: '{}' is not a key",
					Trimmed
				)));
			},
		};

		Current.Keys.push((Key, Value));
	}

	Ok(Out)
}

use std::{
	collections::VecDeque,
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeSet;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::{
	Pool,
	Report,
};
