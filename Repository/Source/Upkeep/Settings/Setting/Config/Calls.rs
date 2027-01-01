//! # Repository::Upkeep::Settings::Setting::Config::Calls: the six calls one repository receives

/// The six calls one repository receives, in the order the shell issued them.
pub const Const: [super::super::Model::Call::ModelCall; 6] = [
	super::super::Model::Call::ModelCall {
		Field: &[],

		Method: "DELETE",

		Path: "branches/Current/protection",
	},
	super::super::Model::Call::ModelCall {
		Field: &[],

		Method: "DELETE",

		Path: "branches/Previous/protection",
	},
	super::super::Model::Call::ModelCall {
		Field: &[("access_level", "organization")],

		Method: "PUT",

		Path: "actions/permissions/access",
	},
	super::super::Model::Call::ModelCall {
		Field: &[],

		Method: "PUT",

		Path: "",
	},
	super::super::Model::Call::ModelCall {
		Field: &[
			("default_workflow_permissions", "write"),
			("can_approve_pull_request_reviews", "true"),
		],

		Method: "PUT",

		Path: "actions/permissions/workflow",
	},
	super::super::Model::Call::ModelCall {
		Field: &[("enabled", "true"), ("allowed_actions", "all")],

		Method: "PUT",

		Path: "actions/permissions",
	},
];
