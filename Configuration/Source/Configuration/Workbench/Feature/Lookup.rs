//! # Configuration::Workbench::Features::Lookup: one workbench's features
//!
//! ## What this is
//!
//! Looks a workbench's feature set up by its type name.
//!
//! ## Why it exists
//!
//! The profile printer and the validator both ask this question, so a miss
//! is answered once, as `None`, instead of being indexed twice.
//!
//! ## What it refuses
//!
//! - A panic on a miss: the answer is `None`.
//! - An invented workbench: only declared types resolve.
//! - A copy: the features borrow from the configuration.

/// One workbench's feature set, borrowed from the configuration.
pub fn Fn<'a>(
	Configuration:&'a crate::Configuration::Struct,

	Name:&str,
) -> Option<&'a crate::Configuration::Workbench::Features::Struct> {
	match &Configuration.Workbench {
		Some(Block) => {
			match &Block.Features {
				Some(Declared) => return Declared.get(Name),

				None => {},
			}
		},

		None => {},
	}

	None
}
