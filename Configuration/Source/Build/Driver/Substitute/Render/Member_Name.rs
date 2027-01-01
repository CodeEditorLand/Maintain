//! # Build::Driver::Substitute::Render::Member_Name: The member's real name: when the extractor recorded a modifier word

/// The member's real name: when the extractor recorded a modifier word
/// (`async`, `get`, ...) as the name, the name is the next identifier in the
/// signature.
pub(crate) fn Fn(Member:&Store::Contract::Schema::Member) -> String {

	let Name = Member.Name.trim();

	if !Modifiers.contains(&Name) {
		return Name.to_string();
	}

	let mut Rest = Member.Signature.trim();

	loop {
		let mut Changed = false;

		for Word in Modifiers {
			match Rest.strip_prefix(Word) {
				Some(Tail) => {
					if Tail.starts_with(' ') || Tail.starts_with('\t') {
						Rest = Tail.trim_start();

						Changed = true;
					}
				},

				None => {},
			}
		}

		if !Changed {
			break;
		}
	}

	let End = Rest
		.find(|Each:char| {
			!(Each.is_ascii_alphanumeric() || Each == '_' || Each == '$')
		})
		.unwrap_or(Rest.len());

	let Found = &Rest[..End];

	match Found.is_empty() {
		true => Name.to_string(),

		false => Found.to_string(),
	}
}

use crate::Build::Driver::{
	Substitute::{
		Contract::{
			Modifiers::Const as Modifiers,
		},
		Hook::{
			Contract::Fn as Contract,
		},
	},
};

use self::Fn as Member_Name;
