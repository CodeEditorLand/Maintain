//! # Format::Model::Run::Native: Run every pass that writes in Rust, one file at a time.
//!
//! ## Contract
//!
//! - `Fn`: Run every pass that writes in Rust, one file at a time.
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Run`; the parent module owns the shared
//!   contract.

/// Run every pass that writes in Rust, one file at a time.
///
/// The line endings go first over the whole list, so a pass that inserts a
/// line never has to think about a carriage return the normaliser has not
/// seen yet. Both loops go through `Runtime::Pool`, so the work is spread
/// over the machine and the outcomes still arrive in walk order.
pub fn Fn(Targets:&[Target::Struct]) -> Type<Vec<Outcome::Struct>> {
	let Ends:Vec<usize> = (0..Targets.len())
		.filter(|Index| Targets[*Index].Kind == Kind::Enum::Dos2Unix)
		.collect();

	let mut Outcomes =
		Pool::Ordered::Fn::Fn(&Ends, |Index| LineEnding::Fn(&Targets[*Index]))?;

	Outcomes.extend(
		Pool::Ordered::Fn::Fn(
			&{
				let Eliminated:Vec<usize> = (0..Targets.len())
					.filter(|Index| {
						Targets[*Index].Kind != Kind::Enum::Dos2Unix
					})
					.collect();

				Eliminated
			},
			|Index| {
				let Each = &Targets[*Index];

				match Each.Kind {
					Kind::Enum::Markdown => Ok(Some(Markdown::Fn(Each)?)),

					Kind::Enum::Rust => {
						let Sorted = Keys::Rust::Fn(Each)?;

						Ok(Some(crate::Format::Model::Run::Merge::Fn(
							Sorted,
							Blank::Rust::Fn(Each)?,
						)))
					},

					Kind::Enum::Prettier => {
						let Blanked = Blank::TypeScript::Fn(Each)?;

						match Keys::Is_Script(&Each.Path) {
							true => {
								let Sorted = Keys::TypeScript::Fn(Each)?;

								Ok(Some(match Blanked {
									Some(Blanked) => {
										crate::Format::Model::Run::Merge::Fn(
											Sorted, Blanked,
										)
									},

									None => Sorted,
								}))
							},

							false => Ok(Blanked),
						}
					},

					_ => Ok(None),
				}
			},
		)?
		.into_iter()
		.flatten(),
	);

	Ok(Outcomes)
}

use std::path::{Path, PathBuf};

use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Format::{
		Context::Tree,
		Kind,
		Model::{Report, Show},
		Outcome,
		Program::{Python, Rust, Shell, TypeScript},
		Rule::{Blank, Keys, LineEnding, Markdown},
		Target,
	},
};
use ::Runtime::Pool;
