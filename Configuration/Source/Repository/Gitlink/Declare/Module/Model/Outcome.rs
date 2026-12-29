//! # Repository::Gitlink::Declare::Module::Model::Outcome: What one `.gitmodules` file's pass produced before anything is printed or

/// What one `.gitmodules` file's pass produced before anything is printed or
/// written.
pub(crate) struct Struct {
	/// The `.gitmodules` path.
	pub(crate) File:PathBuf,

	/// Paths of sections added by `Reconcile`.
	pub(crate) Found:Vec<String>,

	/// Warnings produced by `Reconcile`.
	pub(crate) Warnings:Vec<String>,

	/// The canonical rendering.
	pub(crate) Rendered:String,

	/// The file's original content.
	pub(crate) Held:String,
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
