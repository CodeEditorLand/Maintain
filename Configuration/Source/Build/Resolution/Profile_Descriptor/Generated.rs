//! # Build::Resolution::Profile_Descriptor::Generated: include the generated descriptor table

include!(concat!(
	env!("CARGO_MANIFEST_DIR"),

	"/../../.config/land/generated/Profile_Descriptors.rs"
));
