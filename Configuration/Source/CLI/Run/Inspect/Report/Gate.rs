//! # CLI::Run::Inspect::Report::Gate: Run the shared-model validation gates.
//!
//! ## Contract
//!
//! - `Fn(<Out>) -> Type<()>`: the `Gate` verb: Run the shared-model validation
//!   gates.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Run the shared-model validation gates.
pub fn Fn(Out:Option<std::path::PathBuf>) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let mut Outcomes = crate::Gate::Fn();

	Outcomes.extend(crate::Gate::Shell::Fn(&LandRoot));

	match crate::Boundary::Check::Fn(&LandRoot) {
		Ok(Detail) => {
			Outcomes.push(crate::Gate::Outcome::Struct {
				Detail,
				Name:"MaintainBoundary".to_string(),
				Passed:true,
			});
		},

		Err(Detail) => {
			Outcomes.push(crate::Gate::Outcome::Struct {
				Detail,
				Name:"MaintainBoundary".to_string(),
				Passed:false,
			});
		},
	}

	match crate::Boundary::Check::Check_Elements::Fn(&LandRoot) {
		Ok(Detail) => {
			Outcomes.push(crate::Gate::Outcome::Struct {
				Detail,
				Name:"ElementBoundary".to_string(),
				Passed:true,
			});
		},

		Err(Detail) => {
			Outcomes.push(crate::Gate::Outcome::Struct {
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
			true => Evidential::Record::Word::Enum::Enum::Pass,

			false => Evidential::Record::Word::Enum::Enum::Fail,
		};

		::Runtime::Report::Line::Fn(Word, &[&Each.Name, &Each.Detail]);

		Lines.push_str(&Evidential::Record::Text::Fn(
			Word,
			&[&Each.Name, &Each.Detail],
		));

		Lines.push('\n');

		if !Each.Passed {
			Failed.push(Each.Name.clone());
		}
	}

	match Out {
		Some(Out) => {
			Hosted::File::WriteChanged::Fn(&Out, &Lines).map_err(|Cause| {
				::Generator::Runtime::Error::Enum::IO(std::io::Error::other(
					Cause,
				))
			})?;
		},

		None => {},
	}

	match Failed.is_empty() {
		true => Ok(()),

		false => {
			Err(::Generator::Runtime::Error::Enum::Refused(format!(
				"gates failed: {}",
				Failed.join(", ")
			)))
		},
	}
}

use ::Generator::Runtime::Error::Result::Type;
use ::Runtime::Root;
