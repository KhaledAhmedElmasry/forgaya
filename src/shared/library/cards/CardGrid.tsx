import type { ReactNode } from 'react';

type CardGridProps = {
  /** Names the list where no title stands over it. */
  label?: string;
  children: ReactNode;
};

/** A shelf of posters, in as many columns as the window has room for. */
export function CardGrid({ label, children }: CardGridProps) {
  return (
    <ul
      aria-label={label}
      className="grid grid-cols-[repeat(auto-fill,minmax(clamp(180px,17vw,260px),1fr))] gap-x-[22px] gap-y-[30px]"
    >
      {children}
    </ul>
  );
}
