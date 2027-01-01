//! # Transfer::Repository::Check::Plan: Print the call a dry run would make.

/// Print the call a dry run would make.
pub(crate) fn Fn(Source:&str, DestinationOrg:&str) {

	Report::Detail(
		Word::Plan,

		&[&format!(
			"gh api --method POST repos/{}/transfer -f new_owner={}",

			Source, DestinationOrg
		)],
	);
}

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Runtime::Report;
