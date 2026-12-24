//! # Repository::Gitlink::Declare::Module::Model::Outcome: What one `.gitmodules` file's pass produced before anything is printed or

use std::{
	collections::VecDeque,
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeSet;
use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Pool,
	Report,
};

/// What one `.gitmodules` file's pass produced before anything is printed or
/// written.
pub(crate) struct Struct {
	/// The `.gitmodules` path.
	File:PathBuf,

	/// Paths of sections added by `Reconcile`.
	Found:Vec<String>,

	/// Warnings produced by `Reconcile`.
	Warnings:Vec<String>,

	/// The canonical rendering.
	Rendered:String,

	/// The file's original content.
	Held:String,
}
