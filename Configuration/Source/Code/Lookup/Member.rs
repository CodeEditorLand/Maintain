//! # Code::Lookup::Member: print one member of a named type
//!
//! ## Contract
//!
//! - `Fn(Store:&Path, Rest:&str) -> Result<(), String>`: print one member of a
//!   named type, or candidate members as a hole.
//!
//! ## Limits
//!
//! - One leaf of `Code::Lookup`; the parent module owns the shared contract.

/// Print one member of a named type, or candidate members as a hole.
pub(crate) fn Fn(Store:&Path, Rest:&str) -> Result<(), String> {

	let Some((Name, Wanted)) = Rest.split_once('.') else {
		println!("usage: member <Type>.<Name>");

		return Ok(());
	};

	let (Name, Wanted) = (Name.trim(), Wanted.trim());

	let Each = M!(Let_Some(super::One::Fn(Store, Name)?, Each, {
		println!("hole: type `{Name}` is not in the store");

		return super::Hole::Fn(Store, Name);
	}));

	match Each.Members.iter().find(|Member| Member.Name == Wanted) {
		Some(Member) => {
			println!(
				"{} {}.{} {:<10} {}",

				Each.Kind,

				Each.Name,

				Member.Name,

				Member.Kind,

				Member.Signature
			);

			return Ok(());
		},

		None => {},
	}

	let Candidates:Vec<&Store::Contract::Schema::Member> = Each
		.Members
		.iter()
		.filter(|Member| {
			Member.Name.to_lowercase().contains(&Wanted.to_lowercase())
		})
		.collect();

	if Candidates.is_empty() {
		println!(
			"hole: {} has no member `{Wanted}` (members: {})",

			Each.Name,

			Each.Members.len()
		);
	} else {
		println!("hole: {} has no member `{Wanted}`; candidates:", Each.Name);

		for Member in Candidates.iter().take(12) {
			println!(
				"  {:<10} {:<24} {}",

				Member.Kind, Member.Name, Member.Signature
			);
		}
	}

	Ok(())
}

use std::path::Path;
