import type { ReactNode } from 'react';
import {
  closeWindow,
  minimizeWindow,
  toggleMaximized,
  useIsMaximized,
} from '@/shared/bridge/appWindow';
import { useText } from '@/shared/text';

/**
 * The bar at the top of the window, in place of the one that Windows draws. The window is
 * moved by it, and two presses maximize it. Tauri does both for `data-tauri-drag-region`.
 */
export function TitleBar() {
  const { t } = useText();
  const isMaximized = useIsMaximized();

  return (
    <div data-tauri-drag-region="deep" className="flex h-9 w-full shrink-0 justify-end">
      <WindowButton name={t('window.minimize')} onPress={minimizeWindow}>
        <path d="M1 5.5 H10" />
      </WindowButton>
      <WindowButton
        name={isMaximized ? t('window.restore') : t('window.maximize')}
        onPress={toggleMaximized}
      >
        {isMaximized ? (
          <path d="M3.5 3 V2.5 A1.5 1.5 0 0 1 5 1 H8.5 A1.5 1.5 0 0 1 10 2.5 V6 A1.5 1.5 0 0 1 8.5 7.5 H8 M2.5 3.5 H6 A1.5 1.5 0 0 1 7.5 5 V8.5 A1.5 1.5 0 0 1 6 10 H2.5 A1.5 1.5 0 0 1 1 8.5 V5 A1.5 1.5 0 0 1 2.5 3.5Z" />
        ) : (
          <rect x="1" y="1" width="9" height="9" rx="2" />
        )}
      </WindowButton>
      <WindowButton name={t('window.close')} onPress={closeWindow} isLast>
        <path d="M1.2 1.2 L9.8 9.8 M9.8 1.2 L1.2 9.8" />
      </WindowButton>
    </div>
  );
}

type WindowButtonProps = {
  name: string;
  onPress: () => Promise<void>;
  /** It closes the window, so it looks more serious under the mouse. */
  isLast?: boolean;
  /** The lines of its picture, in a box of 11 by 11. */
  children: ReactNode;
};

/** As on every window, the keyboard does not stop at it. It has Alt+F4 and Win+Arrow. */
function WindowButton({ name, onPress, isLast = false, children }: WindowButtonProps) {
  return (
    <button
      type="button"
      tabIndex={-1}
      aria-label={name}
      title={name}
      onClick={() => onPress()}
      className={`flex h-full w-[46px] items-center justify-center text-quiet active:opacity-70 ${isLast ? 'hover:bg-text hover:text-deep' : 'hover:bg-text/14 hover:text-text'}`}
    >
      <svg
        viewBox="0 0 11 11"
        width={11}
        height={11}
        fill="none"
        stroke="currentColor"
        strokeWidth={1.2}
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden="true"
      >
        {children}
      </svg>
    </button>
  );
}
