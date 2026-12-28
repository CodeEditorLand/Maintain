//! # Knowledge::Dispatch::Producers: each producer's build command, run from the Land root

/// Each producer's build command, run from the Land root.
pub(in crate::Knowledge::Flow::Dispatch) const Const:&[(&str, &str)] = &[
	("Rest", "sh Element/Rest/prepublishOnly.sh"),

	("Wind", "sh Element/Wind/Source/prepublishOnly.sh"),

	("Worker", "sh Element/Worker/Source/prepublishOnly.sh"),

	("Common", "pnpm --dir Element/Common run prepublishOnly"),

	("Sky", "pnpm --dir Element/Sky run prepublishOnly"),

	("Mountain", "cargo build -p Mountain"),
];
