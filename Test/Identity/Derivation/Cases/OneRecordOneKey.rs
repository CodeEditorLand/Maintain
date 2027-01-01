//! # Test::Identity::Derivation::Cases::OneRecordOneKey: Assert one record and its clone produce the same fingerprint.

/// Assert one record and its clone produce the same fingerprint.
#[test]
fn OneRecordOneKey() {

	let Identity = Record();

	assert_eq!(Fingerprint::Fn(&Identity), Fingerprint::Fn(&Identity.clone()));
}

use Identity::Fingerprint;

use crate::Support::Record::Fn as Record;
