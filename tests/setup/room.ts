import { act } from '@testing-library/react';

// jsdom lays nothing out, so nothing in it has a width. Here every part of a page is
// as wide as the page in a window of 1440, until a test makes the window smaller.
const WIDE = 1150;

let width = WIDE;
const watchers = new Set<() => void>();

class MadeUpResizeObserver implements ResizeObserver {
  readonly #tell: () => void;

  constructor(callback: ResizeObserverCallback) {
    this.#tell = () => callback([], this);
  }

  observe() {
    watchers.add(this.#tell);
  }

  unobserve() {
    watchers.delete(this.#tell);
  }

  disconnect() {
    watchers.delete(this.#tell);
  }
}

export function makeRoom() {
  width = WIDE;
  watchers.clear();
  window.ResizeObserver = MadeUpResizeObserver;
  Object.defineProperty(HTMLElement.prototype, 'clientWidth', {
    configurable: true,
    get: () => width,
  });
}

/** Makes the page this wide, as when the viewer pulls at the edge of the window. */
export function resizePageTo(pixels: number) {
  act(() => {
    width = pixels;
    for (const tell of watchers) {
      tell();
    }
  });
}
