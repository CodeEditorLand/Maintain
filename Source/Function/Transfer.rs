//=============================================================================//
// File Path: Element/Maintain/Source/Function/Transfer.rs
//=============================================================================//
// Module: Transfer
//
// Brief Description: Copy one tree into another, and only what differs.
//
// WHY THIS EXISTS:
// ================
//
// Moving documentation between trees is a copy that is safe to repeat: the
// second run finds every file already equal and writes nothing. That only
// holds if sameness is decided by content, so the family reads both sides,
// compares bytes, and copies the files that actually differ.
//
// WHAT IT REFUSES:
// ================
//
// - A deletion: the destination is written, never pruned, so a copy cannot
//   remove work the source does not know about.
// - A timestamp: a file is copied because its bytes differ, not because
//   its date does.
// - A write without a decision: the plan is built first and the verb
//   refuses the copy when `--apply` is absent.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// Walk the source, compare both sides, copy what differs.
pub mod Copy;
