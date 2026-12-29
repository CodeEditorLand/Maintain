//! # Repository::Gitlink::Declare::Module::Link::Reconcile: Add a section for every index gitlink the file does not declare, returning

/// Add a section for every index gitlink the file does not declare, returning
/// the added paths and warnings.
pub(crate) fn Fn(
	At:&Path,

	Document:&mut super::super::Model::Document::Struct,
) -> Type<(Vec<String>, Vec<String>)> {
	let Handle = M!(Take_Ok_Or(
		git2::Repository::open(At),
		Found,
		_,
		return Ok((Vec::new(), Vec::new()))
	));

	let Index = M!(Take_Ok_Or(
		Handle.index(),
		Found,
		_,
		return Ok((Vec::new(), Vec::new()))
	));

	let Declared:BBTreeSet<String> = Document
		.Sections
		.iter()
		.filter_map(|Each| {
			Each.Keys
				.iter()
				.find(|(Key, _)| Key == "path")
				.map(|(_, Value)| Value.clone())
		})
		.collect();

	let mut Added = Vec::new();

	let mut Warnings = Vec::new();

	for Each in Index.iter() {
		if Each.mode != 0o160000 {
			continue;
		}

		let Path = String::from_utf8_lossy(&Each.path).into_owned();

		if Declared.contains(&Path) {
			continue;
		}

		let URL = M!(Let_Some(
			crate::Repository::Gitlink::Declare::Module::Link::URL::Fn(
				&Handle, At, &Path
			),
			URL,
			{
				Warnings.push(format!(
					"{} has no recorded URL - section not added",
					Path
				));

				continue;
			}
		));

		let mut Keys:Vec<(String, String)> = vec![
			("path".to_string(), Path.clone()),
			("url".to_string(), URL),
			("ignore".to_string(), "all".to_string()),
		];

		match crate::Repository::Gitlink::Declare::Module::Link::Branch::Fn(
			At, &Path,
		) {
			Some(Branch) => {
				Keys.push(("branch".to_string(), Branch));
			},

			None => {},
		}

		Document.Sections.push(super::super::Model::Section::Struct {
			Comments:Vec::new(),

			Keys,

			Name:Path.clone(),
		});

		Added.push(Path);
	}

	Ok((Added, Warnings))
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
