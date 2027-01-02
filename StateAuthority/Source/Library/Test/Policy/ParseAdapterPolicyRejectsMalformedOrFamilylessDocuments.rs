//! # StateAuthority::Test::Policy::ParseAdapterPolicyRejectsMalformedOrFamilylessDocuments: Parse Adapter Policy Rejects Malformed Or Familyless Documents

#[test]
pub fn Fn() {
	assert!(ParseAdapterPolicy("not json").is_err());

	assert!(ParseAdapterPolicy("{}").is_err());
}

use crate::Support::Policy::ParseAdapterPolicy::Fn as ParseAdapterPolicy;
