//! # Build::Driver::Substitute::Contract::Producer: The provenance producer stamped on every substitute artefact.

/// The provenance producer stamped on every substitute artefact.
pub(crate) const Const:&str = "Maintain Substitute";

use crate::Build::Driver::{
	Substitute::{
		Hook::{
			Contract::Fn as Contract,
		},
	},
};

use self::Const as Producer;
