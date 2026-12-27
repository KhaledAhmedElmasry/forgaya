/**
 * jsdom knows the `<dialog>` element, but not how it opens and closes. This does what
 * the tests need of it, as the HTML standard says: the keyboard goes to the first thing
 * to press and comes back, Escape closes the one on top, and `close` comes a moment
 * after. It does not keep the keyboard inside, and does not hide the page behind.
 */
export function teachDialogs() {
  const cameFrom = new Map<HTMLDialogElement, Element | null>();

  HTMLDialogElement.prototype.showModal = function () {
    if (this.open) {
      throw new DOMException('It is open already', 'InvalidStateError');
    }
    cameFrom.set(this, document.activeElement);
    this.open = true;
    this.querySelector<HTMLElement>('button, a[href], input')?.focus();
  };

  HTMLDialogElement.prototype.close = function () {
    if (!this.open) {
      return;
    }
    this.open = false;
    const before = cameFrom.get(this);
    cameFrom.delete(this);
    if (before instanceof HTMLElement) {
      before.focus();
    }
    setTimeout(() => this.dispatchEvent(new Event('close')));
  };

  document.addEventListener('keydown', ({ key }) => {
    if (key === 'Escape') {
      [...cameFrom.keys()].at(-1)?.close();
    }
  });
}
