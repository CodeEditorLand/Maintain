// Source: Element/Maintain/Configuration/Source/Codegen/Output/Tier.rs

// Allowed values per capability.

// Resolution: injected tiers (development/test only) first, then the build-time define, then the default.
declare const __DEV__: boolean | undefined;

interface LandTierGlobals {

	__LandTiers?: Record<string, unknown>;
}

declare global {

	interface ImportMeta {
		readonly env: Record<string, string | undefined> & LandTierEnvironment;
	}
}

const Pick = <T extends string>(
	Capability: string,

	Fallback: T,

	FromEnv: string | undefined,
): T => {

	if (typeof __DEV__ !== "undefined" && __DEV__) {
		const Injected = (globalThis as unknown as LandTierGlobals).__LandTiers;

		const FromInjected = Injected?.[Capability];

		if (typeof FromInjected === "string" && FromInjected.length > 0) {
			return FromInjected as T;
		}
	}

	if (typeof FromEnv === "string" && FromEnv.length > 0) {
		return FromEnv as T;
	}

	return Fallback;
};

const Tier = {} as const;

if (typeof __DEV__ !== "undefined" && __DEV__) {

	try {
		console.info("[LandFix:Tier] Wind tier set resolved:", Tier);
	} catch {
		// Production bundles may strip `console`.
	}
}

export default Tier;
