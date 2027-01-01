//! # Repository::Upkeep::Commit::Save::Record::Message: The message one group's commit carries.

/// The message one group's commit carries.
pub fn Fn(Directory:&str, Files:&[String]) -> String {

	let mut Out = format!(
		"save({}): {} file(s)",

		crate::Upkeep::Commit::Save::Group::Label::Fn(Directory),

		Files.len()
	);

	for Each in Files {
		Out.push_str("\n\n- ");

		Out.push_str(Each);
	}

	Out
}
