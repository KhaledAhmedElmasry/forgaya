import { useEffect } from 'react';

/** These come before a press of the mouse, or before the viewer goes to another window. */
const HELPERS = ['Alt', 'Control', 'Meta', 'Shift'];

/**
 * Marks the page while the viewer works with the keyboard. When a dialog closes, the
 * window gives the focus back and can show it, also to who only pressed with the mouse.
 * With this, the line around it and all that goes with it wait for a key.
 */
export function useKeyboardMark() {
  useEffect(() => {
    const page = document.documentElement;
    const onKey = ({ key }: KeyboardEvent) => {
      if (!HELPERS.includes(key)) {
        page.dataset.keyboard = '';
      }
    };
    const onMouse = () => {
      delete page.dataset.keyboard;
    };
    window.addEventListener('keydown', onKey, true);
    window.addEventListener('pointerdown', onMouse, true);
    return () => {
      window.removeEventListener('keydown', onKey, true);
      window.removeEventListener('pointerdown', onMouse, true);
      onMouse();
    };
  }, []);
}
