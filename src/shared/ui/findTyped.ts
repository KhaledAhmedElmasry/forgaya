/** What an item of a list can be found by. */
export type Findable = {
  name: string;
  /** Its number, when it has one. */
  number?: number;
};

/**
 * The place of the item that the viewer means with some letters: its number, or how its
 * name begins. It looks from the one the list is on, and starts over after the last.
 */
export function findTyped(letters: string, items: Findable[], from: number) {
  const typed = letters.toLowerCase();
  // The same letter again and again goes from one to the next.
  const isRepeated = [...typed].every((letter) => letter === typed[0]);
  const isNumber = /^\d+$/.test(typed);
  const start = !isNumber && isRepeated ? from + 1 : from;
  const wanted = !isNumber && isRepeated ? typed.slice(0, 1) : typed;

  const words = items.map(({ name, number }) =>
    isNumber ? `${number ?? ''}` : name.toLowerCase(),
  );
  const whole = words.indexOf(wanted);
  if (whole !== -1) {
    return whole;
  }
  const inOrder = words.map((_, index) => (start + index) % words.length);
  return inOrder.find((index) => words[index]?.startsWith(wanted));
}
