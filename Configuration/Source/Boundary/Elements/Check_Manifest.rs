//! # Boundary::Elements::Check_Manifest: audit one generated tree emit state
//!
//! ## Contract
//!
//! - `Fn(Land_Root, Generated, Out)`: audits one Element's generated tree
//!   against the typed `Store::Derived::Kind::WaterEmitState` rows of its tree
//!   key (the slash-normalized `Generated` path relative to `Land_Root`) read
//!   from `<Land_Root>/Target/Knowledge.redb`: every recorded file must exist
//!   and every file in the tree must be recorded.
//!
//! ## Limits
//!
//! - Reports violations into `Out`; a missing directory yields no violation, a
//!   missing store or a tree without recorded rows reports `missing typed emit
//!   state`.

/// Audit one Element's generated tree against its typed emit state.
pub(in crate::Boundary) fn Fn(
	Land_Root:&Path,

	Generated:&Path,

	Out:&mut Vec<String>,
) {
	if !Generated.is_dir() {
		return;
	}

	let Tree = Spatial::Path::Relative_Or::Fn(Land_Root, Generated);

	let Store_Path =
		Land_Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Rows = match Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::Enum::WaterEmitState,
	) {
		Ok(Rows) => Rows,

		Err(Cause) => {
			Out.push(format!(
				"{}: missing typed emit state for {Tree}: {Cause}",
				Store_Path.display()
			));

			return;
		},
	};

	let mut Listed:Vec<String> = Rows
		.iter()
		.filter_map(|Row| {
			if Text_Of(Row, "Tree").as_deref() != Some(Tree.as_str()) {
				return None;
			}

			Text_Of(Row, "File")
		})
		.collect();

	if Listed.is_empty() {
		Out.push(format!(
			"{}: missing typed emit state for {Tree}",
			Store_Path.display()
		));

		return;
	}

	Listed.sort();

	Listed.dedup();

	for Relative in &Listed {
		if !Generated.join(Relative).is_file() {
			Out.push(format!(
				"{}: typed emit state lists missing file {Relative}",
				Store_Path.display()
			));
		}
	}

	let mut Actual:Vec<String> =
		Hosted::Walk::FilesAnySkipping::Fn(Generated, &[], &[])
			.into_iter()
			.map(|Path| Relative_Text::Fn(Generated, &Path))
			.collect();

	Actual.sort();

	for Relative in Actual {
		if !Listed.contains(&Relative) {
			Out.push(format!(
				"{}: unlisted generated file {Relative}",
				Store_Path.display()
			));
		}
	}
}

fn Text_Of(Row:&Store::Derived::Row::Type, Name:&str) -> Option<String> {
	Row.Values.iter().find_map(|Column| {
		if Column.Name != Name {
			return None;
		}

		match &Column.Value {
			Store::Derived::Value::Enum::Text(Text) => Some(Text.clone()),

			_ => None,
		}
	})
}

use std::path::Path;

use super::super::Report::Relative_Text;
