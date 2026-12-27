const HEX = /#(?:[0-9a-f]{8}|[0-9a-f]{6}|[0-9a-f]{3,4})\b/gi;
const FUNCTION = /\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(/gi;
const NAMED_IN_SVG =
  /\b(?:fill|stroke|stopColor|color)="(?!none|currentColor|var\()[a-z]+"/gi;

/** Lists every color written directly in a source, instead of by its palette name. */
export function strayColors(source: string): string[] {
  return [HEX, FUNCTION, NAMED_IN_SVG].flatMap((kind) => source.match(kind) ?? []);
}
