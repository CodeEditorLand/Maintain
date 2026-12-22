//! # CLI::Run::Gate: Run the shared-model validation gates.
//!
//! ## Contract
//!
//! - `Fn(<Out>) -> Type<()>`: the `Gate` verb: Run the shared-model validation
//!   gates.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is `CLI::Run::Fn`.

use crate::Runtime::{Error::Result::Type, Root};

/// Run the shared-model validation gates.
pub fn Fn(Out:Option<std::path::PathBuf>) -> Type<()> {

	let LandRoot = Root::Fn()?;

	let mut Outcomes = crate::Gate::Fn();

	Outcomes.extend(crate::Gate::Shell::Fn(&LandRoot));

	match crate::Boundary::Check(&LandRoot) {
		Ok(Detail) => {
			Outcomes.push(crate::Gate::Outcome {
				Detail,
				Name:"MaintainBoundary".to_string(),
				Passed:true,
			});
		},

		Err(Detail) => {
			Outcomes.push(crate::Gate::Outcome {
				Detail,
				Name:"MaintainBoundary".to_string(),
				Passed:false,
			});
		},
	}

	match crate::Boundary::Check_Elements(&LandRoot) {
		Ok(Detail) => {
			Outcomes.push(crate::Gate::Outcome {
				Detail,
				Name:"ElementBoundary".to_string(),
				Passed:true,
			});
		},

		Err(Detail) => {
			Outcomes.push(crate::Gate::Outcome {
				Detail,
				Name:"ElementBoundary".to_string(),
				Passed:false,
			});
		},
	}

	let mut Failed:Vec<String> = Vec::new();

	let mut Lines = String::new();

	for Each in &Outcomes {
		let Word = match Each.Passed {
			true => Evidential::Word::Pass,

			false => Evidential::Word::Fail,
		};

		crate::Runtime::Report::Line(Word, &[&Each.Name, &Each.Detail]);

		Lines.push_str(&Evidential::Text(Word, &[&Each.Name, &Each.Detail]));

		Lines.push('\n');

		if !Each.Passed {
			Failed.push(Each.Name.clone());
		}
	}

	match Out {
		Some(Out) => {
			std::fs::write(&Out, Lines)
				.map_err(crate::Runtime::Error::Enum::IO)?;
		},

		None => {},
	}

	match Failed.is_empty() {
		true => Ok(()),

		false => {
			Err(crate::Runtime::Error::Enum::Refused(format!(
				"gates failed: {}",

				Failed.join(", ")
			)))
		},
	}
}
