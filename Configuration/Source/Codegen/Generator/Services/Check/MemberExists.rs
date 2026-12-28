//! # Codegen::Generator::Services::Check::MemberExists: require a recorded schema member
//!
//! ## Contract
//!
//! - `Fn(Schema:&Store::Contract::Schema::Type, Name:&str, Owner:&str) ->
//!   Result<(), String>`: require `Name` to be one of `Schema`'s recorded
//!   member names.
//!
//! ## Limits
//!
//! - Reports the owning row and schema ID in the refusal.

/// Require `Name` to be one of `Schema`'s recorded member names.
pub fn Fn(
	Schema:&Store::Contract::Schema::Type,

	Name:&str,

	Owner:&str,
) -> Result<(), String> {

	match Schema.Members.iter().any(|Each| Each.Name == Name) {
		true => Ok(()),

		false => {
			Err(format!(
				"{Owner}: fact member `{Name}` is absent from schema {}",

				Schema.ID
			))
		},
	}
}
