import type { ReactNode } from 'react';

type CardGridProps = {
  children: ReactNode;
};

/** A shelf of posters, in as many columns as the window has room for. */
export function CardGrid({ children }: CardGridProps) {
  return (
    <ul className="grid grid-cols-[repeat(auto-fill,minmax(150px,1fr))] gap-6">
      {children}
    </ul>
  );
}
