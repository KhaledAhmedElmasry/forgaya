import type { ReactNode } from 'react';

type EmptyStateProps = {
  title: string;
  text: string;
  /** What to press to fill the page. */
  children?: ReactNode;
};

/** Says what a page will hold when there is nothing to show on it yet. */
export function EmptyState({ title, text, children }: EmptyStateProps) {
  return (
    <div className="raised rounded-card px-10 py-11">
      <h2 className="title-box">{title}</h2>
      <p className="mt-2 max-w-xl text-pretty">{text}</p>
      {children && <div className="mt-6">{children}</div>}
    </div>
  );
}
