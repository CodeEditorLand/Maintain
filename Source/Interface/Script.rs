//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Script.rs
//=============================================================================//
// Module: Script
//
// Brief Description: The values the environment and release scripts share.
//
// WHY THIS EXISTS:
// ================
//
// The scripts this family replaces are the ones a build sources before it
// runs: the profile selector, the tier environment, the output-cache
// marker, the generated-artefact wipe, the telemetry capture and the
// bundle signer. Each is one operation, and the profile selector is the one
// that also has its own action. Naming both closed sets here means the
// parser accepts exactly what the dispatcher handles.
//
// WHAT IT REFUSES:
// ================
//
// - Behaviour: no read, no write and no process spawn lives here.
// - A free-form name: both sets are enums the parser accepts whole.
// - A second list: the dispatcher matches both enums exhaustively.
//
// Schema index: this file declares its children and holds no definition.
//=============================================================================//

/// The operation the `profile` script runs.
pub mod Action;

/// The closed set of script operations.
pub mod Verb;
