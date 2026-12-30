import type { ComponentProps } from 'react';

type TextBoxProps = Omit<ComponentProps<'input'>, 'className'>;

/** A box to type one line in. */
export function TextBox(props: TextBoxProps) {
  return (
    <input
      autoComplete="off"
      spellCheck={false}
      className="sunk h-[46px] w-full rounded-control border border-line/70 px-4 hover:border-info text-text placeholder:text-text/75"
      {...props}
    />
  );
}
