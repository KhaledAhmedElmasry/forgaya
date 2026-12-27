import { type ReactNode, useId, useLayoutEffect, useRef } from 'react';
import { createPortal } from 'react-dom';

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
      className="m-auto w-[520px] max-w-[calc(100%-64px)] rounded-card border border-line bg-surface p-8 text-text backdrop:bg-deep/75"
    >
      <h2 id={id} className="font-bold text-xl">
        {title}
      </h2>
      {children}
    </dialog>,
    document.body,
  );
}
