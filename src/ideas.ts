type Ideas = readonly [string, string, string];

export const ENJOY_IDEAS: Record<string, Ideas> = {
  Gaming: ["One hour of gaming", "A long gaming night", "A new game"],
  "Reels and videos": ["Reels, 30 minutes", "A lazy evening", "A month of a paid app"],
  "Movies and series": ["One episode", "Movie night", "Cinema with friends"],
  Music: ["One album, no skipping", "A playlist drive", "A concert or new earphones"],
  "Good food": ["Your favourite snack", "Treat meal", "Dinner somewhere nice"],
  "Going out": ["Chai with a friend", "Day out with friends", "A short trip"],
  "Sleeping in": ["An early night", "No alarm on Sunday", "One full day off"],
  Shopping: ["Browse, no buying", "Something small", "The thing on your wishlist"],
  Sports: ["A quick game", "A proper match", "New gear"],
  Reading: ["A chapter in bed", "A new book", "A bookshop run"],
};

export function rewardIdeas(enjoy: string[], size: 0 | 1 | 2): string[] {
  function pickIdea(n: string) {
    return ENJOY_IDEAS[n]?.[size] ?? n;
  }
  const l = [...new Set([...enjoy, "Good food", "Going out", "Sleeping in"])];
  return l.map(pickIdea).slice(0, 3);
}
