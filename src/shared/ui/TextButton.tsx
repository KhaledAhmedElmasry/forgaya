import type { ComponentProps } from 'react';

type TextButtonProps = Omit<ComponentProps<'button'>, 'className'>;

/** For what a viewer needs rarely, beside the buttons of a card. */
export function TextButton(props: TextButtonProps) {
  return (
    <button
      type="button"
      {...props}
      className="presses inline-flex items-center gap-1.5 font-bold text-sm underline decoration-muted decoration-2 underline-offset-4 hover:decoration-text"
    />
  );
}
