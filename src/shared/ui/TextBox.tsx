import type { ComponentProps } from 'react';

type TextBoxProps = Omit<ComponentProps<'input'>, 'className'>;

/** A box to type one line in. */
export function TextBox(props: TextBoxProps) {
  return (
    <input
      autoComplete="off"
      spellCheck={false}
      className="sunk h-[46px] w-full rounded-control px-4 text-text placeholder:text-quiet hover:brightness-125"
      {...props}
    />
  );
}
