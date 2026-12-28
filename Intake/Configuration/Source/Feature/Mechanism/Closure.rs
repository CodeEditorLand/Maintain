//! # Feature::Mechanism::Closure: add one mechanism and its requirements
//!
//! ## Contract
//!
//! - `Fn(Name:&str, Into:&mut Vec<String>, Depth:u32) -> Result<(), String>`:
//!   add one mechanism and everything it requires.
//!
//! ## Limits
//!
//! - One leaf of `Feature::Mechanism`; the parent module owns the shared
//!   contract.

/// Add one mechanism and everything it requires.
///
/// Refuses an unknown name and a recursion depth above 32 (mechanism:
/// `Result` `Err` arms).
pub(crate) fn Fn(
	Name:&str,

	Into:&mut Vec<String>,

	Depth:u32,
) -> Result<(), String> {

	match Depth > 32 {
		true => {
			return Err(format!(
				"the mechanism graph does not terminate at {}",

				Name
			));
		},

		false => {},
	}

	let Dependencies = match crate::Feature::Contract::Graph::Const
		.iter()
		.find(|Each| Each.0 == Name)

	{
		Some(It) => It.1,

		None => {
			return Err(format!(
				"unknown mechanism `{}`; known mechanisms are {}",

				Name,

				crate::Feature::Contract::Known::Fn().join(", ")
			));
		},
	};

	Into.push(Name.to_string());

	for Each in Dependencies {
		crate::Feature::Mechanism::Closure::Fn(Each, Into, Depth + 1)?;
	}

	Ok(())
}
