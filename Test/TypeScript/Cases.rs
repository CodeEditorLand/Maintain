//! # Test::TypeScript::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Artifact_Machine_Runs_Plan_Model_Render_Verify_Commit`,
//!   `AsConst_Satisfies_Declaration_Is_A_Value`,
//!   `AsConst_Satisfies_Model_Round_Trips`,
//!   `Commit_Is_A_Dry_Run_Effect_Without_Writing`,
//!   `Default_Export_Is_Patchable`, `Refuses_A_Schema_Collision`,
//!   `Refuses_A_Symbol_Collision`, `Refuses_A_Transition_Out_Of_Order`,
//!   `Replaces_Only_The_Generated_Initialiser`, `Round_Trips_Every_Value_Kind`,
//!   `Store_Generation_Machine_Advances_And_Validates_Effect`,
//!   `Table_Render_Parse_Render_Is_Byte_Equal`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cases/Artifact_Machine_Runs_Plan_Model_Render_Verify_Commit.rs"]
pub mod Artifact_Machine_Runs_Plan_Model_Render_Verify_Commit;

#[path = "Cases/AsConst_Satisfies_Declaration_Is_A_Value.rs"]
pub mod AsConst_Satisfies_Declaration_Is_A_Value;

#[path = "Cases/AsConst_Satisfies_Model_Round_Trips.rs"]
pub mod AsConst_Satisfies_Model_Round_Trips;

#[path = "Cases/Commit_Is_A_Dry_Run_Effect_Without_Writing.rs"]
pub mod Commit_Is_A_Dry_Run_Effect_Without_Writing;

#[path = "Cases/Default_Export_Is_Patchable.rs"]
pub mod Default_Export_Is_Patchable;

#[path = "Cases/Refuses_A_Schema_Collision.rs"]
pub mod Refuses_A_Schema_Collision;

#[path = "Cases/Refuses_A_Symbol_Collision.rs"]
pub mod Refuses_A_Symbol_Collision;

#[path = "Cases/Refuses_A_Transition_Out_Of_Order.rs"]
pub mod Refuses_A_Transition_Out_Of_Order;

#[path = "Cases/Replaces_Only_The_Generated_Initialiser.rs"]
pub mod Replaces_Only_The_Generated_Initialiser;

#[path = "Cases/Round_Trips_Every_Value_Kind.rs"]
pub mod Round_Trips_Every_Value_Kind;

#[path = "Cases/Store_Generation_Machine_Advances_And_Validates_Effect.rs"]
pub mod Store_Generation_Machine_Advances_And_Validates_Effect;

#[path = "Cases/Table_Render_Parse_Render_Is_Byte_Equal.rs"]
pub mod Table_Render_Parse_Render_Is_Byte_Equal;
