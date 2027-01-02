//! # Build::Driver::CLI::Producer::Rest_Producer: the producer side of the `Rest/Tree` junction: the one place that knows how the tree is made

/// The producer side of the `Rest/Tree` junction: the one place that knows how
/// the tree is made.
///
/// The profile environment is the producer's input: every pair is passed to
/// `Rest server`, so the tree closed through the seam is the one the profile
/// asked for (`Prepare()` forwards the resolved environment).
pub(crate) struct ProducerRest_Producer {
	/// The resolved `Rest` binary to run as `Rest server`.
	pub(crate) Program: String,

	/// The `Element/Rest` directory the server runs in.
	pub(crate) Directory: PathBuf,

	/// The profile environment pairs passed to the server process.
	pub(crate) Environment: Vec<(String, String)>,
}

pub mod ImplProducer;

use std::path::PathBuf;

use self::ProducerRest_Producer as Rest_Producer;
use crate::Build::Driver::CLI::{
	Resolve::Build::Fn as Build,
	Stage::Prepare::Fn as Prepare,
};
