/** The id GitHub gives a heading, so that the anchors work in both places, and on the guides. */
export function anchorOf(text: string): string {
	return text
		.toLowerCase()
		.replace(/<[^>]*>/g, '')
		.replace(/[^\p{L}\p{N}\s_-]/gu, '')
		.trim()
		.replace(/\s/g, '-');
}
