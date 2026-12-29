//! # Release::Bump: write one version into every manifest that states one
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Target, Apply) -> Type<Vec<Struct>>`: reads the root
//!   `Cargo.toml` and every `[workspace] members` manifest that declares its
//!   own `package.version`, replaces the workspace and member versions with
//!   `Target`, writes only when `Apply` is true, and returns the members that
//!   declared a version with their previous version.
//! - `MUST` preserve comments, key order and whitespace outside the replaced
//!   version (mechanism: `toml_edit` document edit).
//! - `MUST NOT` write when `Apply` is false (mechanism: `if Apply` in `Fn`).
//! - `MUST` read and parse every manifest before the first write (mechanism:
//!   the pool builds `Pending` before any `Commit`).
//! - Refuses an unreadable or unparseable manifest, and a `[workspace]` or
//!   `[workspace.package]` that is not a table (mechanism: `Enum::Manifest`).
//! - Does not edit a member that inherits the workspace version or declares no
//!   `package.version`, and omits it from the returned list (mechanism:
//!   `Stamped` returning `None`).
//!
//! ## Limits
//!
//! - Does not derive a version; `Target` is the caller's.
//! - Does not walk directories; members come from the root's `[workspace]
//!   members`.
//! - Does not report whether the root file changed; `Commit`'s bool is
//!   discarded.
//!
//! Because: a re-serialised document would reorder and reformat comments and
//! keys a person chose, so one value is replaced in place.
//!
//! Implementation detail: `Manifest`, `Version` and `Name` are the three
//! constants the scanner reads, and `Read`, `Parse`, `Members`, `Rooted`,
//! `Stamped`, `Named` and `Commit` are the seven steps of that one operation.

pub mod Config;

pub mod Edit;

pub mod Source;

/// Read every manifest that states a version, and write the new one.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a manifest cannot be read, parsed, or edited.
pub fn Fn(LandRoot:&Path, Target:&str, Apply:bool) -> Type<Vec<Struct>> {
	let Root = LandRoot.join(crate::Release::Bump::Config::Manifest::Const);

	let Before = crate::Release::Bump::Source::Read::Fn(&Root)?;

	let mut Document = crate::Release::Bump::Source::Parse::Fn(&Before, &Root)?;

	crate::Release::Bump::Edit::Rooted::Fn(&mut Document, Target)?;

	let Listed = crate::Release::Bump::Source::Members::Fn(&Document);

	// Every member manifest is its own read, parse and one-value edit, so the
	// scan runs on the pool and keeps the member order; the writes below stay
	// sequential and in the same order.
	let Pending:Vec<(PathBuf, String, DocumentMut, Struct)> = Pool::Ordered::Fn::Fn(
		&Listed,

		|Each:&String| -> Type<Option<(PathBuf, String, DocumentMut, Struct)>> {
			let At = LandRoot.join(Each).join(crate::Release::Bump::Config::Manifest::Const);

			let Text = crate::Release::Bump::Source::Read::Fn(&At)?;

			let mut Next = crate::Release::Bump::Source::Parse::Fn(&Text, &At)?;

			let Current = M!(Take_Some_Or(
				crate::Release::Bump::Edit::Stamped::Fn(&mut Next, Target),

				Current,

				return Ok(None)
			));

			let Title = M!(Take_Some_Or(crate::Release::Bump::Edit::Named::Fn(&Next), Title, Each.clone()));

			Ok(Some((
				At.clone(),

				Text,

				Next,

				Struct { Name:Title, Path:At, Version:Current },
			)))
		},
	)?
	.into_iter()
	.flatten()
	.collect();

	if Apply {
		crate::Release::Bump::Edit::Commit::Fn(&Root, &Before, &Document)?;

		for (At, Text, Next, _) in &Pending {
			crate::Release::Bump::Edit::Commit::Fn(At, Text, Next)?;
		}
	}

	let mut Found:Vec<Struct> = Vec::new();

	for (_, _, _, Each) in Pending {
		Found.push(Each);
	}

	Ok(Found)
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use toml_edit::{DocumentMut, Item, Table, Value, value};

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Release::Member::Struct,
};
use ::Runtime::Pool;
