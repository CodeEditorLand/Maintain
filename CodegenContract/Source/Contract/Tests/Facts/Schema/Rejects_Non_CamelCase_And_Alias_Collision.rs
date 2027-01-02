//! # Contract::Tests::Facts::Schema::Rejects_Non_CamelCase_And_Alias_Collision: non-camelCase wire names and alias collisions are reported

/// Non-camelCase wire names and alias collisions are reported by the schema validator.
#[test]
fn Schema_Rejects_Non_CamelCase_And_Alias_Collision() {
	let Types = vec![Type_Def {
		Name:String::from("SampleDTO"),

		Contract:String::from("Sample"),

		Kind:String::from("struct"),

		Doc:String::new(),

		Pins:Vec::new(),

		Fields:vec![
			Field {
				Name:String::from("entry_id"),

				Type:Primitive::Fn("string"),

				Optional:false,

				Nullable:false,

				Alias:vec![String::from("id")],

				Doc:String::new(),
			},
			Field {
				Name:String::from("id"),

				Type:Primitive::Fn("string"),

				Optional:false,

				Nullable:false,

				Alias:Vec::new(),

				Doc:String::new(),
			},
		],

		Items:Vec::new(),
	}];

	let Problems = Facts::Validate_Schema(&Types);

	assert!(Problems.iter().any(|Each| Each.contains("not camelCase")));

	assert!(Problems.iter().any(|Each| Each.contains("collides")));
}

use crate::Contract::Facts;

use crate::Contract::Model::{Field, Type_Def};

use crate::Contract::Tests::Support::Primitive;
