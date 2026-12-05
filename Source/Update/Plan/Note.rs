
//! # Update::Plan::Note: something a reader is owed that is not an action
//!
//! ## What this is
//!
//! One line of a plan that is neither a command nor a write, and still
//! changes what a reader should do next.
//!
//! ## Why it exists
//!
//! A plan is not only a list of moves. Some answers are neither a command
//! nor a write and still matter: a chained dependency whose version the
//! current mode leaves alone, a mode that never touches npm, a Python tree
//! with no lock file to prove anything against. A note is where those go,
//! so a plan never has to choose between inventing an action and staying
//! silent.
//!
//! ## What it refuses
//!
//! - Work: a note is never carried out, so nothing here can move a file.
//! - A count without a subject: the text names what it is about.
//! - A decision: the note reports what the mode means, it never judges it.

/// Something a reader is owed that is not an action.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The one line the plan prints for this note.
	pub Text:String,
}
