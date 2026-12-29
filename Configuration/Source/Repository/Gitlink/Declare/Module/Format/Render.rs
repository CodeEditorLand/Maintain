//! # Repository::Gitlink::Declare::Module::Format::Render: Render a document in the canonical shape, comments included.

/// Render a document in the canonical shape, comments included.
pub(crate) fn Fn(Document:&super::super::Model::Document::Struct) -> String {
	let mut Out = Hosted::Text::Builder::Struct::New();

	for Comment in &Document.Prelude {
		Out.Line(Comment);
	}

	if !Document.Prelude.is_empty() {
		Out.Line("");
	}

	for (Index, Each) in Document.Sections.iter().enumerate() {
		if Index > 0 {
			Out.Line("");
		}

		for Comment in &Each.Comments {
			Out.Line(Comment);
		}

		Out.Line(&format!("[submodule \"{}\"]", Each.Name));

		let mut Keys = Each.Keys.clone();

		// The tree convention is `ignore = all`; a section written by
		// `git submodule add` has no such line, so the renderer supplies it
		// rather than only re-emitting what the file happened to hold.
		if !Keys.iter().any(|(Key, _)| Key == "ignore") {
			Keys.push(("ignore".to_string(), "all".to_string()));
		}

		Keys.sort_by(|Left, Right| {
			crate::Repository::Gitlink::Declare::Module::Format::Order::Fn(
				&Left.0,
			)
			.cmp(
				&crate::Repository::Gitlink::Declare::Module::Format::Order::Fn(
					&Right.0,
				),
			)
		});

		for (Key, Value) in Keys {
			Out.Line(&format!("	{} = {}", Key, Value));
		}
	}

	Out.Finish()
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
