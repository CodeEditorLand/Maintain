//! # Build::Driver::Verify::Discard: The generated discard vocabulary, relative to the Land root.

use std::{collections::HashMap, fs, path::Path};
use serde::Serialize;
use crate::{
	Build::Resolution::Route::Table::Route_Row::Struct,
	Runtime::Error::{Enum, Result::Type},
};

use self::Const as Discard;
use crate::Build::Driver::Verify::Destination::Const as Destination;
use crate::Build::Driver::Verify::Producer::Const as Producer;
use crate::Build::Driver::Verify::Resources::Struct as Resources;
use crate::Build::Driver::Verify::Ipc::Struct as Ipc;
use crate::Build::Driver::Verify::Body::Struct as Body;
use crate::Build::Driver::Verify::Manifest::Struct as Manifest;
use crate::Build::Driver::Verify::Fn as Fn;
use crate::Build::Driver::Verify::Allow_Noop::Fn as Allow_Noop;

/// The generated discard vocabulary, relative to the Land root.
pub(crate) const Const:&str = "Element/Mountain/Configuration/Source/IPC/Generated/DiscardVocabulary.json";
