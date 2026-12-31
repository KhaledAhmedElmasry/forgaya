import { type ReactNode, useId, useLayoutEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import { TitleBar } from './TitleBar';

type DialogProps = {
  title: string;
  /** The viewer closed it, also with Escape. It has to stop being drawn then. */
  onClose: () => void;
  children: ReactNode;
};

/**
 * A question or a message over the page. It is open for as long as it is drawn. The
 * window keeps the keyboard inside it, and gives it back to where it was after.
 */
export function Dialog({ title, onClose, children }: DialogProps) {
  const id = useId();
  const box = useRef<HTMLDialogElement>(null);

  // Closed before React takes it off the page, or the keyboard could not go back.
  useLayoutEffect(() => {
    const dialog = box.current;
    dialog?.showModal();
    return () => dialog?.close();
  }, []);

  // At the end of the body, so it takes no looks from the place that asked for it.
  return createPortal(
    <dialog
      ref={box}
      aria-labelledby={id}
      // It is still open when a dialog inside it closed, or when it opened again.
      onClose={({ currentTarget }) => {
        if (!currentTarget.open) {
          onClose();
        }
      }}
      className="size-full max-h-none max-w-none flex-col bg-deep/65 text-text open:flex backdrop:bg-transparent"
    >
      <div className="flex min-h-0 flex-1 flex-col overflow-y-auto px-8 pt-9 pb-8">
        <div className="glass m-auto w-full max-w-[520px] animate-pop rounded-panel p-8 [--glass-depth:62%]">
          <h2 id={id} className="title-box text-balance">
            {title}
          </h2>
          {children}
        </div>
      </div>
      {/* The last one, so the keyboard starts in the question. The page behind, and the bar
          there, can not be pressed while it is open. */}
      <div className="absolute inset-x-0 top-0">
        <TitleBar />
      </div>
    </dialog>,
    document.body,
  );
}
