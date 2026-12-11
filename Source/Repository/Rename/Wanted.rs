//! # Repository::Rename::Wanted: the house spelling of a repository name
//!
//! ## What this is
//!
//! A GitHub repository name in the tree's spelling: every `-` segment
//! capitalised and every case of `vscode` mapped to `Land`.
//!
//! ## Why it exists
//!
//! The shell this verb ports ran `sed -E 's/vscode/Land/gI'` over a
//! hyphen-split name. Keeping the transform here means the rename target is
//! one value the caller can print before it acts.
//!
//! ## What it refuses
//!
//! - An empty segment: it contributes nothing, because there is no letter
//!   to capitalise.
//!
//! Implementation detail: `Fn` is the only function here.

/// The house spelling: each `-` segment capitalised, `vscode` mapped to `Land`.
pub fn Fn(Name:&str) -> String {
	let Joined:String = Name
		.split('-')
		.map(|Each| {
			let mut Chars = Each.chars();

			match Chars.next() {
				Some(First) => {
					format!("{}{}", First.to_uppercase(), Chars.as_str())
				},

				None => String::new(),
			}
		})
		.collect();

	// The shell's `sed -E 's/vscode/Land/gI'`: case-insensitive, global.
	let Lower = Joined.to_ascii_lowercase();

	let mut Out = String::with_capacity(Joined.len());

	let mut At = 0usize;

	while At < Joined.len() {
		if Lower[At..].starts_with("vscode") {
			Out.push_str("Land");

			At += 6;

			continue;
		}

		Out.push(Joined.as_bytes()[At] as char);

		At += 1;
	}

	Out
}
