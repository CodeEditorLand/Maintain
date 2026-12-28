// Mirror of every `Mountain.emit("sky://...")` call site, plus
// whether Sky has a listener installed for it.

export type SkyChannelName = (typeof SkyChannels)[number]["Name"];

export const SkyChannels = [
	{

		"EmittedFrom": [""],

		"ListenedFromSky": false,

		"Name": "",
	},
] as const;

export const SkyChannelCount = 0;
