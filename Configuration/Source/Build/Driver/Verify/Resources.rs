//! # Build::Driver::Verify::Resources: Resource expectations for the crawled graph.

use std::{collections::HashMap, fs, path::Path};
use serde::Serialize;
use crate::{
	Build::Resolution::Route::Table::Route_Row::Struct,
	Runtime::Error::{Enum, Result::Type},
};

use self::Struct as Resources;
use crate::Build::Driver::Verify::Destination::Const as Destination;
use crate::Build::Driver::Verify::Producer::Const as Producer;
use crate::Build::Driver::Verify::Discard::Const as Discard;
use crate::Build::Driver::Verify::Ipc::Struct as Ipc;
use crate::Build::Driver::Verify::Body::Struct as Body;
use crate::Build::Driver::Verify::Manifest::Struct as Manifest;
use crate::Build::Driver::Verify::Fn as Fn;
use crate::Build::Driver::Verify::Allow_Noop::Fn as Allow_Noop;

/// Resource expectations for the crawled graph.
#[derive(Debug, Serialize)]
pub(crate) struct Struct<'a> {
	/// Minimum number of crawled resource nodes.
	Min:usize,

	/// URL substrings that must appear in the crawled graph.
	Required:&'a [String],
}
