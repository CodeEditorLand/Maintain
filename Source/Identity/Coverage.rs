//! # Identity::Coverage: how much of a domain the capture established, and its
//! digest
//!
//! ## What this is
//!
//! Four answers a domain can give about its own completeness - every input was
//! observed, some were, none were, or the domain does not apply - and the
//! digest of what was captured, carried by the two variants that have one.
//!
//! ## Why it exists
//!
//! A fingerprint is only as authoritative as the inputs it actually represents,
//! and a build script cannot observe every transitive input - a native linker
//! invocation, a generated source, a compiler argument Cargo never states. The
//! alternative to this type is silence, and silence reads as completeness. A
//! later evaluation policy can then accept `Partial` for a local build and
//! refuse it for a release without the derivation changing at all.
//!
//! The digest used to sit beside the coverage as a `String`, so `Unresolved`
//! with `""` and `Complete` with `""` were both constructible. Here the digest
//! is an argument of the two variants that have one, so `Complete` cannot be
//! built without a valid `Digest`, and `Unresolved` cannot carry one at all.
//!
//! ## What it refuses
//!
//! - A percentage: a count of inputs nobody enumerated is a guess with a
//!   decimal point, so the claim stays one of four words.
//! - A default: a domain states its own coverage, and a domain that states
//!   nothing is a missing field rather than a `Complete`.
//! - A fifth word: `Complete` and `Partial` describe observation, `Unresolved`
//!   describes its absence, and `NotApplicable` describes the domain - adding a
//!   synonym would let two spellings mean one thing.
//! - A digest under `Unresolved` or `NotApplicable`: a domain that established
//!   nothing has nothing to digest, and the decoder refuses one that claims
//!   otherwise.
//! - A missing or malformed digest under `Complete` or `Partial`: the decoder
//!   parses the text through `Digest::Parse`, so the empty string and
//!   `not-a-digest` are refused at the boundary rather than carried.
//!
//! Implementation detail: `Wire`, `Held` and `Nothing` are used by the serde
//! implementations alone. The wire shape is the published v1 domain object -
//! `{"Digest": ..., "Coverage": ...}` - which is why the coverage serialises as
//! its domain rather than as a bare word.

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};

/// How much of one domain the capture established, with its digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {
	/// Every input this domain claims was observed.
	Complete(super::Digest::Type),

	/// Some inputs were observed and others are known to be missing.
	Partial(super::Digest::Type),

	/// Nothing could be established, so the domain carries no digest.
	Unresolved,

	/// The domain does not apply to this build.
	NotApplicable,
}

impl Enum {
	/// The digest behind this domain, or none when it established nothing.
	pub fn Digest(&self) -> Option<&super::Digest::Type> {
		match self {
			Enum::Complete(Each) | Enum::Partial(Each) => Some(Each),

			Enum::Unresolved | Enum::NotApplicable => None,
		}
	}

	/// The word this coverage is spelled by.
	pub fn Word(&self) -> &'static str {
		match self {
			Enum::Complete(_) => "Complete",

			Enum::Partial(_) => "Partial",

			Enum::Unresolved => "Unresolved",

			Enum::NotApplicable => "NotApplicable",
		}
	}
}

/// The published v1 domain object, read back.
#[derive(Deserialize)]
struct Wire {
	/// The digest text, empty for the variants that have none.
	Digest:String,

	/// The coverage word.
	Coverage:String,
}

/// The digest one of the two variants that carry one states.
fn Held(Text:&str) -> Result<super::Digest::Type, String> {
	match super::Digest::Type::Parse(Text) {
		Some(Each) => Ok(Each),

		None => {
			Err(format!("{Text:?} is not 64 lowercase hexadecimal characters"))
		},
	}
}

/// Refuse a digest stated by a coverage that has none.
fn Nothing(Text:&str) -> Result<(), String> {
	match Text.is_empty() {
		true => Ok(()),

		false => {
			Err(format!("{Text:?} is stated for a coverage that has no digest"))
		},
	}
}

impl Serialize for Enum {
	fn serialize<Each:Serializer>(
		&self,

		Serializer:Each,
	) -> Result<Each::Ok, Each::Error> {
		use serde::ser::SerializeStruct;

		let mut Out = Serializer.serialize_struct("Domain", 2)?;

		Out.serialize_field(
			"Digest",
			match self.Digest() {
				Some(Each) => Each.Text(),

				None => "",
			},
		)?;

		Out.serialize_field("Coverage", self.Word())?;

		Out.end()
	}
}

impl<'De> Deserialize<'De> for Enum {
	fn deserialize<Each:Deserializer<'De>>(
		Deserializer:Each,
	) -> Result<Enum, Each::Error> {
		let Wire { Digest, Coverage } = Wire::deserialize(Deserializer)?;

		let Out = match Coverage.as_str() {
			"Complete" => {
				Enum::Complete(Held(&Digest).map_err(Each::Error::custom)?)
			},

			"Partial" => {
				Enum::Partial(Held(&Digest).map_err(Each::Error::custom)?)
			},

			"Unresolved" => {
				Nothing(&Digest).map_err(Each::Error::custom)?;

				Enum::Unresolved
			},

			"NotApplicable" => {
				Nothing(&Digest).map_err(Each::Error::custom)?;

				Enum::NotApplicable
			},

			Other => {
				return Err(Each::Error::custom(format!(
					"{Other:?} is not a coverage word"
				)));
			},
		};

		Ok(Out)
	}
}
