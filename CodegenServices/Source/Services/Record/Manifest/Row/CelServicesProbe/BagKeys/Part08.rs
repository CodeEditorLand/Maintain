//! # CodegenServices::Services::Record::Manifest::Row::CelServicesProbe::BagKeys::Part08: authored `CelServicesProbe` bag keys 120-136 of 136
//!
//! ## Contract
//!
//! - `Fn() -> Vec<BagKey>`: these authored `Services.d.ts` bag keys verbatim in
//!   authored order; `All::Fn` concatenates the parts in order.
//!
//! ## Limits
//!
//! - Data only; `Bag::Fn` owns the row and `Check::Validate::Fn` resolves the
//!   fact references.

pub(crate) fn Fn() -> Vec<BagKey> {
	vec![
			BagKey {
				Name:"EditorResolver".to_string(),

				TS:"\tEditorResolver?: unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"editorResolverService".to_string(),
					Symbol:"IEditorResolverService".to_string(),
					Module:"vs/workbench/services/editor/common/editorResolverService.ts".to_string(),
					Line:Some(26),
					SourceSHA256:"3d8b5661ed7a2ce14cf91437a9e655f4b6fe5573c36724e42403382ee488c59d".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"RegisteredEditorPriority".to_string(),

				TS:"\tRegisteredEditorPriority?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/services/editor/common/editorResolverService.ts#RegisteredEditorPriority".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/services/editor/common/editorResolverService.ts".to_string(),
					Line:Some(145),
					SourceSHA256:"3d8b5661ed7a2ce14cf91437a9e655f4b6fe5573c36724e42403382ee488c59d".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"IFileCoverage".to_string(),

				TS:"\tIFileCoverage?: unknown;".to_string(),

				Fact:None,

				FactMember:None,
			},

			BagKey {
				Name:"InlineCompletionsUnification".to_string(),

				TS:"\tInlineCompletionsUnification?: unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"inlineCompletionsUnificationService".to_string(),
					Symbol:"IInlineCompletionsUnificationService".to_string(),
					Module:"vs/workbench/services/inlineCompletions/common/inlineCompletionsUnification.ts".to_string(),
					Line:Some(20),
					SourceSHA256:"d1fca51f080ec8245a44c88b680f3c4191c29e67ebb954e69934c1f7cc1a02dc".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"InlineCompletionsUnificationService".to_string(),

				TS:"\tInlineCompletionsUnificationService?: unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"inlineCompletionsUnificationService".to_string(),
					Symbol:"IInlineCompletionsUnificationService".to_string(),
					Module:"vs/workbench/services/inlineCompletions/common/inlineCompletionsUnification.ts".to_string(),
					Line:Some(20),
					SourceSHA256:"d1fca51f080ec8245a44c88b680f3c4191c29e67ebb954e69934c1f7cc1a02dc".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"LinkPresentation".to_string(),

				TS:"\tLinkPresentation?: unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"linkPresentationService".to_string(),
					Symbol:"ILinkPresentationService".to_string(),
					Module:"vs/platform/dataChannel/common/dataChannel.ts".to_string(),
					Line:Some(31),
					SourceSHA256:"e0a9994cee000a0b7cf2e22ab6f3a46b91be976861427f334109aae3bb79c333".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"LinkPresentationService".to_string(),

				TS:"\tLinkPresentationService?: unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"linkPresentationService".to_string(),
					Symbol:"ILinkPresentationService".to_string(),
					Module:"vs/platform/dataChannel/common/dataChannel.ts".to_string(),
					Line:Some(31),
					SourceSHA256:"e0a9994cee000a0b7cf2e22ab6f3a46b91be976861427f334109aae3bb79c333".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"LiveTestResult".to_string(),

				TS:"\tLiveTestResult?: unknown;".to_string(),

				Fact:None,

				FactMember:None,
			},

			BagKey {
				Name:"ObservableValue".to_string(),

				TS:"\tObservableValue?: unknown;".to_string(),

				Fact:None,

				FactMember:None,
			},

			BagKey {
				Name:"ProblemMatcherRegistry".to_string(),

				TS:"\tProblemMatcherRegistry?: unknown;".to_string(),

				Fact:None,

				FactMember:None,
			},

			BagKey {
				Name:"Range".to_string(),

				TS:"\tRange?: unknown;".to_string(),

				Fact:None,

				FactMember:None,
			},

			BagKey {
				Name:"TestCoverage".to_string(),

				TS:"\tTestCoverage?: unknown;".to_string(),

				Fact:None,

				FactMember:None,
			},

			BagKey {
				Name:"TestLiveTestResult".to_string(),

				TS:"\tTestLiveTestResult?: unknown;".to_string(),

				Fact:None,

				FactMember:None,
			},

			BagKey {
				Name:"Title".to_string(),

				TS:"\tTitle?: unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"titleService".to_string(),
					Symbol:"ITitleService".to_string(),
					Module:"vs/workbench/services/title/browser/titleService.ts".to_string(),
					Line:Some(11),
					SourceSHA256:"66a0d3dbeb6bbe4771b791c334096f67821e28843338f53d545cb58e7541db1d".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"UndoRedo".to_string(),

				TS:"\tUndoRedo?: unknown;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"undoRedoService".to_string(),
					Symbol:"IUndoRedoService".to_string(),
					Module:"vs/platform/undoRedo/common/undoRedo.ts".to_string(),
					Line:Some(10),
					SourceSHA256:"4dec7d09a00032a0702ecb815223b4bf78fc8705bbf26b4896b64d52e82a5b75".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"observableValue".to_string(),

				TS:"\tobservableValue?: unknown;".to_string(),

				Fact:None,

				FactMember:None,
			},

			BagKey {
				Name:"WorkingCopy".to_string(),

				TS:"\tWorkingCopy?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"workingCopyService".to_string(),
					Symbol:"IWorkingCopyService".to_string(),
					Module:"vs/workbench/services/workingCopy/common/workingCopyService.ts".to_string(),
					Line:Some(15),
					SourceSHA256:"d8cc788cc9777c8cf2337a7d4e4677740e5d2b290dceb963c1f2f65d60b5f0bc".to_string(),
				}),

				FactMember:None,
			},
	]
}

use crate::Services::Record::{
	BagKey::RecordBagKey as BagKey,
	FactRef::RecordFactRef as FactRef,
};
