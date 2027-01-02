//! # CodegenServices::Services::Record::Manifest::Row::CelServicesProbe::BagKeys::Part04: authored `CelServicesProbe` bag keys 52-68 of 136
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
				Name:"callHierarchyProvider".to_string(),

				TS:"\t/** Top-level aliases for the hierarchy registries (same instances). */\n\tcallHierarchyProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/editor/common/languageFeatureRegistry.ts#LanguageFeatureRegistry".to_string(),
					Symbol:"".to_string(),
					Module:"vs/editor/common/languageFeatureRegistry.ts".to_string(),
					Line:Some(56),
					SourceSHA256:"e820def57b6761f4f62383316c12ee623e27c1672f12285092e42361ee6760f6".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"typeHierarchyProvider".to_string(),

				TS:"\ttypeHierarchyProvider?: CelLanguageFeatureRegistryLike;".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/editor/common/languageFeatureRegistry.ts#LanguageFeatureRegistry".to_string(),
					Symbol:"".to_string(),
					Module:"vs/editor/common/languageFeatureRegistry.ts".to_string(),
					Line:Some(56),
					SourceSHA256:"e820def57b6761f4f62383316c12ee623e27c1672f12285092e42361ee6760f6".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Markers".to_string(),

				TS:"\tMarkers?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"markerService".to_string(),
					Symbol:"IMarkerService".to_string(),
					Module:"vs/platform/markers/common/markers.ts".to_string(),
					Line:Some(219),
					SourceSHA256:"1a9d9aa8de259806acc79be04ad6003deb220619a23ee36e5c11b144940cf859".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"SCM".to_string(),

				TS:"\tSCM?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"scm".to_string(),
					Symbol:"ISCMService".to_string(),
					Module:"vs/workbench/contrib/scm/common/scm.ts".to_string(),
					Line:Some(35),
					SourceSHA256:"67498123371d51b49b7dcbab3e0486fd3189184520b6fa78a2594a54d02bada8".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"SCMService".to_string(),

				TS:"\tSCMService?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"scm".to_string(),
					Symbol:"ISCMService".to_string(),
					Module:"vs/workbench/contrib/scm/common/scm.ts".to_string(),
					Line:Some(35),
					SourceSHA256:"67498123371d51b49b7dcbab3e0486fd3189184520b6fa78a2594a54d02bada8".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"SCMView".to_string(),

				TS:"\t/** `ISCMViewService`: focused-repository selection (`onDidFocusRepository`, `focusedRepository`). */\n\tSCMView?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"scmView".to_string(),
					Symbol:"ISCMViewService".to_string(),
					Module:"vs/workbench/contrib/scm/common/scm.ts".to_string(),
					Line:Some(250),
					SourceSHA256:"67498123371d51b49b7dcbab3e0486fd3189184520b6fa78a2594a54d02bada8".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"SCMViewService".to_string(),

				TS:"\tSCMViewService?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"scmView".to_string(),
					Symbol:"ISCMViewService".to_string(),
					Module:"vs/workbench/contrib/scm/common/scm.ts".to_string(),
					Line:Some(250),
					SourceSHA256:"67498123371d51b49b7dcbab3e0486fd3189184520b6fa78a2594a54d02bada8".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"QuickDiff".to_string(),

				TS:"\tQuickDiff?: CelQuickDiffServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"quickDiff".to_string(),
					Symbol:"IQuickDiffService".to_string(),
					Module:"vs/workbench/contrib/scm/common/quickDiff.ts".to_string(),
					Line:Some(23),
					SourceSHA256:"72145b7459dba5639f980136699857ad2f34e5e33ca53816c14effbc14a68cdc".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"QuickDiffService".to_string(),

				TS:"\tQuickDiffService?: CelQuickDiffServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"quickDiff".to_string(),
					Symbol:"IQuickDiffService".to_string(),
					Module:"vs/workbench/contrib/scm/common/quickDiff.ts".to_string(),
					Line:Some(23),
					SourceSHA256:"72145b7459dba5639f980136699857ad2f34e5e33ca53816c14effbc14a68cdc".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TestService".to_string(),

				TS:"\tTestService?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"testService".to_string(),
					Symbol:"ITestService".to_string(),
					Module:"vs/workbench/contrib/testing/common/testService.ts".to_string(),
					Line:Some(28),
					SourceSHA256:"56130f2476bf6131ef77366e37c39290a3db1a3d2da449e593a054b6846d11be".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Tests".to_string(),

				TS:"\tTests?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"testService".to_string(),
					Symbol:"ITestService".to_string(),
					Module:"vs/workbench/contrib/testing/common/testService.ts".to_string(),
					Line:Some(28),
					SourceSHA256:"56130f2476bf6131ef77366e37c39290a3db1a3d2da449e593a054b6846d11be".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TestProfileService".to_string(),

				TS:"\tTestProfileService?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"testProfileService".to_string(),
					Symbol:"ITestProfileService".to_string(),
					Module:"vs/workbench/contrib/testing/common/testProfileService.ts".to_string(),
					Line:Some(19),
					SourceSHA256:"45e8c0ab9b26b260d431614d93ed429de3d0c4aa75ec6969e0babeb0bd55fd5a".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TestProfiles".to_string(),

				TS:"\tTestProfiles?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"testProfileService".to_string(),
					Symbol:"ITestProfileService".to_string(),
					Module:"vs/workbench/contrib/testing/common/testProfileService.ts".to_string(),
					Line:Some(19),
					SourceSHA256:"45e8c0ab9b26b260d431614d93ed429de3d0c4aa75ec6969e0babeb0bd55fd5a".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TestResultService".to_string(),

				TS:"\tTestResultService?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"testResultService".to_string(),
					Symbol:"ITestResultService".to_string(),
					Module:"vs/workbench/contrib/testing/common/testResultService.ts".to_string(),
					Line:Some(73),
					SourceSHA256:"4e87bea1ef85506cbe02481a4d516bcdabfd497b20bac65f1359fcf0da745859".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TestResults".to_string(),

				TS:"\tTestResults?: Record<string, unknown>;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"testResultService".to_string(),
					Symbol:"ITestResultService".to_string(),
					Module:"vs/workbench/contrib/testing/common/testResultService.ts".to_string(),
					Line:Some(73),
					SourceSHA256:"4e87bea1ef85506cbe02481a4d516bcdabfd497b20bac65f1359fcf0da745859".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"Configuration".to_string(),

				TS:"\tConfiguration?: { reloadConfiguration?: () => unknown };".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"configurationService".to_string(),
					Symbol:"IConfigurationService".to_string(),
					Module:"vs/platform/configuration/common/configuration.ts".to_string(),
					Line:Some(15),
					SourceSHA256:"d4697b2d545924bc8d285f4ace61673dcad9d2e727230e7eb29b03ebaba4d5cc".to_string(),
				}),

				FactMember:None,
			},

			BagKey {
				Name:"TextFile".to_string(),

				TS:"\t/** `ITextFileService` short alias; same instance as `TextFileService`. */\n\tTextFile?: CelTextFileServiceLike;".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"textFileService".to_string(),
					Symbol:"ITextFileService".to_string(),
					Module:"vs/workbench/services/textfile/common/textfiles.ts".to_string(),
					Line:Some(23),
					SourceSHA256:"9c23fbd414a2666f742ee0c6706627eae46145065bce197e973646bd967fd0fc".to_string(),
				}),

				FactMember:None,
			},
	]
}

use crate::Services::Record::{
	BagKey::RecordBagKey as BagKey,
	FactRef::RecordFactRef as FactRef,
};
