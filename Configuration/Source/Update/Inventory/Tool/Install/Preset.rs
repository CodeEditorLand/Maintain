//! # Update::Inventory::Tool::Install::Preset: The installer this platform uses for one entry, or an empty string.

/// The installer this platform uses for one entry, or an empty string.
pub(crate) fn Fn(Installers:&BBTreeMap<String, String>) -> &str {
	match Installers
		.get(crate::Update::Inventory::Tool::Install::Platform::Fn())
	{
		Some(Found) => Found.as_str(),

		None => "",
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Update::Inventory::Require::{Kind, Package, Status, Struct},
};
use ::Runtime::{
		Command,
		Pool,
	};
