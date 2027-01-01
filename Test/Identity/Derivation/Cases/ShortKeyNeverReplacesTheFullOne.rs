//! # Test::Identity::Derivation::Cases::ShortKeyNeverReplacesTheFullOne: Assert the JSON projection contains the full key and no `+Build.` short form.

/// Assert the JSON projection contains the full key and no `+Build.` short
/// form.
#[test]
fn ShortKeyNeverReplacesTheFullOne() {
	let Identity = Record();

	let Build = Fingerprint::Fn(&Identity);

	let Envelope = Render::Fn(
		Render::Projection::RenderProjection::JSON,
		&Identity,
		&Build,
	);

	assert!(Envelope.contains(Build.Text()));

	assert!(!Envelope.contains("+Build."));
}

use Identity::{Fingerprint, Render};

use crate::Support::Record::Fn as Record;
