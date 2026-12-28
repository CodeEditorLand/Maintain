//! # Knowledge::Dispatch::Command_For: the declared command for an Element, when one is declared

/// The declared command for `Element`, when one is declared.
pub(in crate::Knowledge::Flow::Dispatch) fn Fn(
	Element:&str,
) -> Option<&'static str> {

	super::Producers::Const
		.iter()
		.find(|(Known, _)| *Known == Element)
		.map(|(_, Command)| *Command)
}
