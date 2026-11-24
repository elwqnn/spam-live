export function wilson(wins: number, games: number) {
	if (games <= 0) return null;
	const spread = 1.96 * Math.sqrt((wins * (games - wins)) / games + 0.9604);
	return {
		low: Math.max(0, (wins + 1.9208 - spread) / (games + 3.8416)),
		high: Math.min(1, (wins + 1.9208 + spread) / (games + 3.8416))
	};
}
