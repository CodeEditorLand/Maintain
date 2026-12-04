//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Update.rs
//=============================================================================//
// Module: Update
//
// Brief Description: The verbs the `update` command dispatches.
//
// WHY THIS EXISTS:
// ================
//
// The update pass grew from one pass into six verbs a maintainer types, and
// each of them has to be named once, parsed once and dispatched once. That
// name is a value, not a string: the parser lists exactly these verbs in its
// help, the dispatcher cannot reach a branch that does not exist, and a new
// verb is one variant plus one arm the compiler insists on.
//
// The enum lives here rather than beside the binary because the dispatcher
// is part of the library: `Run` reads it, and a binary type cannot be named
// from a library module.
//
// WHAT IT REFUSES:
// ================
//
// - A free-form name: the parser accepts only these variants, so a typo is
//   refused before any file is read.
// - A second list: the help text and the dispatcher read this set, so there
//   is no parallel table to fall out of step.
// - Behaviour: a verb names what to do, never how.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// One update operation the `update` verb dispatches.
pub mod Verb;
