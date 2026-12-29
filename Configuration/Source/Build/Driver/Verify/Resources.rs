//! # Build::Driver::Verify::Resources: Resource expectations for the crawled graph.

/// Resource expectations for the crawled graph.
#[derive(Debug, Serialize)]
pub(crate) struct Struct<'a> {
	/// Minimum number of crawled resource nodes.
	pub(super) Min:usize,

	/// URL substrings that must appear in the crawled graph.
	pub(super) Required:&'a [String],
}

use std::{collections::HashMap, fs, path::Path};

use serde::Serialize;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Driver::Verify::{
		Allow_Noop::Fn as Allow_Noop,
		Body::Struct as Body,
		Destination::Const as Destination,
		Discard::Const as Discard,
		Fn,
		IPC::Struct as IPC,
		Manifest::Struct as Manifest,
		Producer::Const as Producer,
	},
};
use self::Struct as Resources;
