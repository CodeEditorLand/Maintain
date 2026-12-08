//! # Identity::Render: the same identity, said the way a consumer reads it
//!
//! ## What this is
//!
//! One entry point over a closed set of projections: the minimal address, the
//! console version string, the qualified build address, the filesystem name,
//! and the machine-readable envelope that carries the record and its full key.
//!
//! ## Why it exists
//!
//! A name is a projection of an identity, not the identity itself. Before this
//! file a consumer built the string it wanted and everyone else parsed it back,
//! which is how a target triple's hyphens and a version's build metadata start
//! meaning different things in different programs. Here every consumer asks for
//! a projection by name and no consumer parses one.
//!
//! The key is a `Digest` rather than a `&str`, so a projection cannot be handed
//! a value that is not a full key and then show twelve characters of it.
//!
//! ## What it refuses
//!
//! - A parse: nothing reads a rendered string back into an identity, so the
//!   rendering direction is the only direction.
//! - A truncated authority: `Version` and the qualified form carry twelve
//!   characters, and `Json` always carries the full key, because the short form
//!   addresses nothing.
//! - A positional grammar: the filesystem form joins its parts with hyphens and
//!   is never split on them, since identifiers, prereleases and target triples
//!   all contain hyphens.
//! - A local path: no projection states one.
//! - A date: the standard says a date is not an identity, so no projection
//!   invents one.
//! - A second canonical form in the envelope: `Json` embeds the record under
//!   the `Identity` profile, which is the shape the v1 vectors publish.
//!
//! Implementation detail: `Short` is used by every projection that shows a key.

pub mod Address;

pub mod Projection;

/// How many hexadecimal characters a projection shows of the build key.
const Width:usize = 12;

/// Render one projection of one identity.
pub fn Fn(
	Projection:Projection::Enum,

	Identity:&super::Struct,

	Build:&super::Digest::Type,
) -> String {
	let Key = Short(Build);

	match Projection {
		Projection::Enum::Minimal => format!("{}/{Key}", Identity.Product),

		Projection::Enum::Version => {
			format!("{}+Build.{Key}", Identity.Version)
		},

		Projection::Enum::Json => {
			format!(
				"{{\"Identity\":{},\"Build\":\"{}\"}}",
				super::Canonical::Fn(super::Profile::Enum::Identity, Identity),
				Build.Text()
			)
		},

		Projection::Enum::Qualified(Each) => {
			format!(
				"{}/{}/{}/{}/{}/{}/{}/{Key}",
				Identity.Product,
				Each.Form,
				Each.Edition,
				Each.Evaluation,
				Identity.Version,
				Each.Target,
				Each.ArtifactRole
			)
		},

		Projection::Enum::Filesystem(Each) => {
			format!(
				"{}-{}-{}-{}-{}-{}-{}-{Key}",
				Identity.Product,
				Each.Form,
				Each.Edition,
				Each.Evaluation,
				Identity.Version,
				Each.Target,
				Each.ArtifactRole
			)
		},
	}
}

/// The display width of a build key, or the key itself when it is shorter.
fn Short(Build:&super::Digest::Type) -> &str {
	let Text = Build.Text();

	match Text.len() > Width {
		true => &Text[..Width],

		false => Text,
	}
}
