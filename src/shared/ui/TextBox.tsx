import type { ComponentProps } from 'react';

type TextBoxProps = Omit<ComponentProps<'input'>, 'className'>;

/** A box to type one line in. */
export function TextBox(props: TextBoxProps) {
  return (
    <input
      autoComplete="off"
      spellCheck={false}
      className="h-[42px] w-full rounded-control border border-line bg-raised px-4 text-text placeholder:text-text/75"
      {...props}
    />
  );
}
