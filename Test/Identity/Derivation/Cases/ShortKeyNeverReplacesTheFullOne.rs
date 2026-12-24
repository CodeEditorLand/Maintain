//! # Test::Identity::Derivation::Cases::ShortKeyNeverReplacesTheFullOne: Assert the JSON projection contains the full key and no `+Build.` short form.

use Identity::{Fingerprint, Render};

use crate::Support::Record::Fn as Record;

/// Assert the JSON projection contains the full key and no `+Build.` short
/// form.
#[test]
fn Fn() {
	let Identity = Record();

	let Build = Fingerprint::Fn(&Identity);

	let Envelope =
		Render::Fn(Render::Projection::Enum::JSON, &Identity, &Build);

	assert!(Envelope.contains(Build.Text()));

	assert!(!Envelope.contains("+Build."));
}
