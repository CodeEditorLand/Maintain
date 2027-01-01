//! # Query::Demand::Session::Evaluate: answer one named demand

impl super::DemandSession {

	/// Answer one named demand.
	///
	/// # Errors
	///
	/// Returns an error for an unsupported Require version or missing Element,
	/// an unknown or unsupported demand, a missing, ambiguous or inherited
	/// required type, an unlowered required member, or a refused lowering.
	pub fn Evaluate(&self, Request:&Request, Name:&str) -> Result<Reply> {
		match Request.Version == 1 && !Request.Element.is_empty() {
			true => {},

			false => {
				return Err(
					"unsupported Require version or missing Element".into()
				);
			},
		}

		let Demand = M!(Take_Some_Or(Request.Query.get(Name), It, {
			return Err(format!("unknown demand: {}", Name));
		}));

		match Demand.Family == "Type.Resolve"
			&& Demand.Source == "VSCode"
			&& Demand.Representation
				== ::DeriveEditor::Editor::Project::Contract::Schema::Const
			&& !Demand.Required.is_empty()

			&& !Demand.Type.is_empty()

		{
			true => {},

			false => {
				return Err(format!(
					"unsupported demand: this pilot answers Type.Resolve over \
					 VSCode at {}",
					::DeriveEditor::Editor::Project::Contract::Schema::Const
				));
			},
		}

		let Revision = self.Revision.to_string();

		let Key = (Demand.Scope.clone(), Demand.Type.clone());

		let Existing = self.Inputs.borrow().get(&Key).copied();

		let Input = M!(Take_Some_Or(Existing, It, {
			let Text = self.Read(&Demand.Scope)?;

			// Resolve the relative class imports at the same pinned revision
			// outside the tracked function, then intern them with the source so
			// one demand over the same module and closure is lowered once.
			let Dependencies = self.Imported(&Demand.Scope, &Text)?;

			let Encoded = M!((serde_json::to_string(&Dependencies)) |> Context("import closure"))?;

			let Interned = SourceInput::new(
				&self.Store,

				Demand.Scope.clone(),

				Revision.clone(),

				Demand.Type.clone(),

				Text,

				Encoded,
			);

			self.Inputs.borrow_mut().insert(Key, Interned);

			Interned
		}));

		let Decoded:Lowered = M!(Take_Ok(
			serde_json::from_str(&Lower(&self.Store, Input)),

			It,

			Cause,

			{
				return Err(Cause.to_string());
			}
		));

		let Projection:Projection = match Decoded {
			Lowered::Projection(It) => It,

			Lowered::Refused(Reason) => {
				return Err(Reason);
			},
		};

		let Types:Vec<&::DeriveEditor::Editor::Project::Model::Type::ProjectModelRow> =
			Projection
				.Module
				.Type
				.iter()
				.filter(|Each| Each.Name == Demand.Type)
				.collect();

		match Types.len() == 1 && Types[0].Extends.is_none() {
			true => {},

			false => {
				return Err(format!(
					"required type `{}` is missing, ambiguous or inherited",

					Demand.Type
				));
			},
		}

		for Each in &Demand.Required {
			let Members:Vec<
				&::DeriveEditor::Editor::Project::Model::Operation::ModelOperationRow,

			> = Types[0]
				.Operation
				.iter()
				.filter(|Member| &Member.Name == Each)
				.collect();

			match Members.is_empty()

				|| Members.iter().any(|Member| {
					Member.Unsupported.is_some() || Member.Body.is_none()
				}) {
				true => {
					return Err(format!(
						"required member `{}` is not lowered",

						Each
					));
				},

				false => {},
			}
		}

		Ok(Reply {
			Demand:Name.to_owned(),

			Element:Request.Element.clone(),

			Projection,

			Revision,

			Schema:"Land.Development.QueryReply/0",

			Status:"Candidate",
		})
	}
}

use ::DeriveEditor::Editor::Project::Contract::Projection::ContractProjection as Projection;

use super::super::{
	Contract::{
		Reply::ContractReply as Reply,
		Request::ContractRequestRow as Request,
		Result::ContractResultType as Result,
	},
	Evaluation::{
		Lower::Fn as Lower,
		Lowered::EvaluationLowered as Lowered,
		SourceInput::EvaluationSourceInput as SourceInput,
	},
};
