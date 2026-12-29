/** The mark beside a message, which tells an error from a warning, or `null` without one. */
export function noticeMark(words: HTMLElement) {
  const mark = (words.closest('p') ?? words).querySelector('svg')?.parentElement;
  if (mark == null) {
    return null;
  }
  return ['danger', 'warning'].find((color) => mark.classList.contains(`text-${color}`));
}
