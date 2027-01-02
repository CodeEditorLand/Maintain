//! # Build::Coordinator::Test: coordinator unit tests
//!
//! ## Contract
//!
//! - One leaf per test; `Plan_Of::Fn` builds a plan from ordered `(Kind, Name)`
//!   rows and `Gate::Struct` is the deterministic release gate for a blocking
//!   fake stage (no sleeps; `New`, `Wait` and `Release` method leaves).
//!
//! ## Limits
//!
//! - Tests use only an in-process fake runner and write no repository artifact.

mod Empty_Plan_Completes_Without_A_Stage;

mod Stage_Kind_Maps_Export_Hooks_And_Read_Only_Classification;

mod Runs_Stages_In_Order_And_Publishes_Progress;

mod Stage_Failure_Stops_Later_Stages_And_Preserves_Message;

mod Cancel_Settles_Running_Stage_And_Late_Result_Is_Not_Applied;

mod Invalidate_Bumps_Generation_And_Late_Completion_Is_Stale;

mod Zero_Timeout_Settles_TimedOut;

mod Stage_Timeout_Override_Beats_Session_Timeout;

mod Busy_Rejects_Different_Plan_And_Same_Plan_Coalesces;

mod Check_Mode_Refuses_Writing_Stage_And_Enters_Read_Only_Guard;

mod Shutdown_Settles_Active_Run_And_Refuses_New_Runs;

mod Plan_Of;

mod Gate;
