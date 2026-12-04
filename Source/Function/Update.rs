//=============================================================================//
// File Path: Element/Maintain/Source/Function/Update.rs
//=============================================================================//
// Module: Update
//
// Brief Description: Decide, then carry out, the dependency update.
//
// WHY THIS EXISTS:
// ================
//
// The update pass answers three questions in three places, and the order
// between them is the design: what will happen (a plan, computed without
// touching the disk), whether one particular write is allowed (one refusal
// rule, asked by the plan), and what actually happened (the apply, which
// runs every command before it writes anything). The children below are
// those three answers plus the facts and the verbs they need - which
// manifests own a workspace, how a plan is printed, which ecosystem a run
// covers, what the tooling inventory requires, the resolution check the
// policy names, and the dispatch that ties one intent to all of them.
//
// WHAT IT REFUSES:
// ================
//
// - A second spawn site: every program a plan names is run through
//   `Function::Command`, never from here.
// - A plan that writes: building one reads manifests, the lock file and
//   the policy, and nothing else.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// Carry out the commands of a plan, then its writes.
pub mod Apply;

/// Which ecosystem one run covers.
pub mod Ecosystem;

/// Build the plan one mode decides, without touching the disk.
pub mod Plan;

/// Decide whether one write is refused, and say why.
pub mod Refuse;

/// The `update` verb: one intent over the whole tree.
pub mod Run;

/// Render a plan as the lines the verb prints.
pub mod Show;

/// Read the tooling inventory, probe it, install what is absent.
pub mod Tools;

/// Run the policy's resolution check, under its deadline.
pub mod Verify;

/// Report which manifests own a Cargo workspace.
pub mod Workspace;
