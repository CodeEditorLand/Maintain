//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Suffix::Add_Suffix_Token: Add the suffix one token names and its kebab-case spelling.
//!
//! ## Contract
//!
//! - `Fn`: add the suffix one token names and its kebab-case spelling.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Emit::Suffix`; the parent module
//!   owns the shared contract.

/// Add the suffix one token names and its kebab-case spelling.
pub fn Fn(Token:&str, Out:&mut Vec<String>) {

	let Raw = if let Some(Rest) = Token.strip_prefix("sky://") {
		Rest.split_once('/').map(|(_, Tail)| Tail).unwrap_or("")
	} else {
		match Token.rfind(|Char| Char == '.' || Char == ':' || Char == '/') {
			Some(At) => &Token[At + 1..],

			None => Token,
		}
	};

	if Raw.is_empty() {
		return;
	}

	if !Out.iter().any(|Each| Each.as_str() == Raw) {
		Out.push(Raw.to_string());
	}

	let Kebab = Kebab(Raw);

	if !Kebab.is_empty()

		&& Kebab != Raw
		&& !Out.iter().any(|Each| Each.as_str() == Kebab)

	{
		Out.push(Kebab);
	}
}

use crate::SkyChannel::Extract::Emit::Suffix::Kebab::Fn as Kebab;
