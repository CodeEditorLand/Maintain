//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Plan/Note.rs
//=============================================================================//
// Module: Note
//
// Brief Description: Something a reader is owed that is not an action.
//
// WHY THIS EXISTS:
// ================
//
// A plan is not only a list of moves. Some answers are neither a command
// nor a write and still change what a reader should do next: a chained
// dependency whose version the current mode leaves alone, a mode that
// never touches npm, a Python tree with no lock file to prove anything
// against. A note is where those go, so a plan never has to choose between
// inventing an action and staying silent.
//
// WHAT IT REFUSES:
// ================
//
// - Work: a note is never carried out, so nothing here can move a file.
// - A count without a subject: the text names what it is about.
// - A decision: the note reports what the mode means, it never judges it.
//=============================================================================//

/// Something a reader is owed that is not an action.
#[derive(Debug, Clone)]
pub struct Note {
	/// The one line the plan prints for this note.
	pub Text:String,
}
