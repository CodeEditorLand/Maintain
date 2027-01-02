//! # Test::Watch::Plan::PlanAccessorsMatchStageWorkAndVerificationProjection: plan accessors match stage work and verification projection JSON.

/// Plan accessors match stage work and verification projection JSON.
#[test]
fn PlanAccessorsMatchStageWorkAndVerificationProjection() {
	let Root = Repo_Root();

	let Plan = Gate_Plan(&Root);

	let Json = Plan.To_JSON();

	let Json_Stages = Json["stages"].as_array().expect("stages array");

	assert_eq!(Json_Stages.len(), Plan.Stages.len());

	assert_eq!(
		Plan.Stage_Keys(),
		Plan.Stages.iter().map(|Each| Each.Key.clone()).collect::<Vec<_>>()
	);

	assert_eq!(
		Plan.Stage_IDs(),
		Plan.Stages
			.iter()
			.map(|Each| Each.Stage.ID().to_string())
			.collect::<Vec<_>>()
	);

	assert_eq!(
		Plan.Stage_Keys(),
		Json_Stages
			.iter()
			.map(|Each| Each["key"].as_str().unwrap_or("").to_string())
			.collect::<Vec<_>>()
	);

	assert_eq!(
		Plan.Stage_IDs(),
		Json_Stages
			.iter()
			.map(|Each| Each["id"].as_str().unwrap_or("").to_string())
			.collect::<Vec<_>>()
	);

	assert_eq!(
		Plan.Validator_Names(),
		Plan.Verification
			.Validators
			.iter()
			.map(|Each| Each.Name.clone())
			.collect::<Vec<_>>()
	);

	assert_eq!(
		Plan.Gate_Names(),
		Plan.Verification
			.Gates
			.iter()
			.map(|Each| Each.Name.clone())
			.collect::<Vec<_>>()
	);

	assert_eq!(
		Plan.Scenario_Names(),
		Plan.Verification
			.Scenarios
			.iter()
			.map(|Each| Each.Name.clone())
			.collect::<Vec<_>>()
	);

	assert_eq!(
		Plan.Shard_Names(),
		Plan.Verification
			.Shards
			.iter()
			.map(|Each| Each.Name.clone())
			.collect::<Vec<_>>()
	);

	assert_eq!(Plan.Closure_Shard_Names(), Plan.Shards);

	assert_eq!(Json["closure_shards"], serde_json::json!(Plan.Shards));

	assert_eq!(Json["reasons"], serde_json::json!(Plan.Impact_Reasons));
}

use crate::Support::Gate_Plan::Fn as Gate_Plan;
use crate::Support::Repo_Root::Fn as Repo_Root;
