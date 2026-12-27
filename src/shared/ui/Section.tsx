import { type ReactNode, useId } from 'react';

type SectionProps = {
  title: string;
  children: ReactNode;
};

/** A part of a page, under its own title. */
export function Section({ title, children }: SectionProps) {
  const id = useId();

  return (
    <section aria-labelledby={id} className="flex flex-col gap-4">
      <h2 id={id} className="font-bold text-xl">
        {title}
      </h2>
      {children}
    </section>
  );
}
