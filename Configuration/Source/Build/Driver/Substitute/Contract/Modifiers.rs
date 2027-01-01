//! # Build::Driver::Substitute::Contract::Modifiers: Modifier words that the member extractor may record as a member's name.

/// Modifier words that the member extractor may record as a member's name.
pub(crate) const Const:&[&str] = &[
	"async",

	"static",

	"get",

	"set",

	"public",

	"private",

	"protected",

	"readonly",

	"declare",

	"abstract",

	"override",
];

use crate::Build::Driver::{
	Substitute::{
		Hook::{
			Contract::Fn as Contract,
		},
	},
};

use self::Const as Modifiers;
