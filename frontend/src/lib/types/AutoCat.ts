export type Tier = 'auto' | 'review' | 'none';

export interface ScoreEntry {
	kind: 'category' | 'tag';
	label: string;
	distance: number;
	tier: Tier;
}

export interface Evaluation {
	auto_tags: string[];
	review_tags: string[];
	auto_category: string;
	review_category: string;
	scores: ScoreEntry[];
	is_confident: boolean;
}
