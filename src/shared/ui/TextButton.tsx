import type { ComponentProps } from 'react';

type TextButtonProps = Omit<ComponentProps<'button'>, 'className'>;

/** For what a viewer needs rarely, beside the button of the same row. */
export function TextButton(props: TextButtonProps) {
  return (
    <button
      type="button"
      {...props}
      className="presses whitespace-nowrap rounded-full px-3 py-2 text-quiet hover:text-text hover:underline underline-offset-4"
    />
  );
}
