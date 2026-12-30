import type { Colour } from "./api";

export const COLOURS: { id: Colour; name: string }[] = [
  { id: "amber", name: "Amber" },
  { id: "sage", name: "Sage" },
  { id: "blue", name: "Blue" },
  { id: "rose", name: "Rose" },
];

export function showColour(c: Colour) {
  document.documentElement.dataset.colour = c;
}
