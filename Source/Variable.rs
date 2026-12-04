//=============================================================================//
// File Path: Element/Maintain/Source/Variable.rs
//=============================================================================//
// Module: Variable
//
// Brief Description: The values Land assumes before it reads any file.
//
// WHY THIS EXISTS:
// ================
//
// A constant is not behaviour: it is the answer Land gives when nothing
// else has spoken. Keeping those answers in one namespace means a verb
// cannot quietly disagree with the policy loader about what "default"
// means, and a reader can see the whole baseline in one place.
//
// WHAT IT REFUSES:
// ================
//
// - Behaviour: nothing here reads, writes or spawns.
// - A value that belongs in `Policy.json`: only what the file may omit
//   lives here, never what the file is expected to decide.
// - A second home: a constant used by one function may sit beside it, but
//   anything shared belongs in this namespace.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// The defaults the policy loader merges a partial file over.
pub mod Default;
