// Source: Element/Maintain/Configuration/Source/Codegen/Tier.rs

// Allowed values per capability.

__ALIASES__;

// Resolution: injected tiers first, then the environment, then the default.
const EnvMeta = ((import.meta as unknown as { env?: Record<string, string> })
	.env ?? {}) as Record<string, string | undefined>;

const Injected =
	(globalThis as { __LandTiers?: Record<string, unknown> }).__LandTiers ?? {};

const Pick = <T extends string>(Capability: string, Fallback: T): T => {

	const FromInjected = Injected[Capability];

	if (typeof FromInjected === "string" && FromInjected.length > 0) {
		return FromInjected as T;
	}

	const FromEnv = EnvMeta[`Tier${Capability}`];

	if (typeof FromEnv === "string" && FromEnv.length > 0) {
		return FromEnv as T;
	}

	return Fallback;
};

const Tier = __TIER__;

try {

	console.info("[LandFix:Tier] Wind tier set resolved:", Tier);
} catch {

	// Production bundles may strip `console`.
}

export default Tier;
