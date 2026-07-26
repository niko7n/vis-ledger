interface SuggestedTag {
	tag: string;
	distance: number;
	occurrences?: number; // TODO: Might be dropped in the future
}
