//! # Repository::Gitlink::Declare::Module::Model::Outcome: What one `.gitmodules` file's pass produced before anything is printed or

/// What one `.gitmodules` file's pass produced before anything is printed or
/// written.
pub struct Struct {
	/// The `.gitmodules` path.
	pub File:PathBuf,

	/// Paths of sections added by `Reconcile`.
	pub Found:Vec<String>,

	/// Warnings produced by `Reconcile`.
	pub Warnings:Vec<String>,

	/// The canonical rendering.
	pub Rendered:String,

	/// The file's original content.
	pub Held:String,
}

use std::{
	collections::VecDeque,
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeSet;
use Evidential::Record::Word::Enum::Enum as Word;
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::{Pool, Report};
