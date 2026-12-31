import { getCurrentWindow } from '@tauri-apps/api/window';
import { useEffect, useState } from 'react';

export const minimizeWindow = () => getCurrentWindow().minimize();
export const toggleMaximized = () => getCurrentWindow().toggleMaximize();
/** The same as the cross that Windows draws: Forgaya can stay near the clock. */
export const closeWindow = () => getCurrentWindow().close();

/** Whether the window fills the screen, also when that was not done with a button. */
export function useIsMaximized(): boolean {
  const [isMaximized, setIsMaximized] = useState(false);

  useEffect(() => {
    let isOpen = true;
    const ask = () =>
      getCurrentWindow()
        .isMaximized()
        .then(
          (answer) => isOpen && setIsMaximized(answer),
          // Then the button only shows the wrong one of its two pictures.
          () => {},
        );
    ask();
    window.addEventListener('resize', ask);
    return () => {
      isOpen = false;
      window.removeEventListener('resize', ask);
    };
  }, []);

  return isMaximized;
}
