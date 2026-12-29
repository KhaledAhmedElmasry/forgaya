import type { ReactNode } from 'react';

type ActionsProps = {
  /** The button that plays the title, and the one that marks all of it. */
  children: ReactNode;
};

/** What the viewer can do with a title. */
export function Actions({ children }: ActionsProps) {
  return (
    <div className="mt-[26px] flex flex-wrap items-center gap-3.5 [--button-height:46px] [--button-width:190px]">
      {children}
    </div>
  );
}
