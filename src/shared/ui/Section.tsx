import { type ReactNode, useId } from 'react';

type SectionProps = {
  title: string;
  children: ReactNode;
};

/** A part of a page, with its own title. */
export function Section({ title, children }: SectionProps) {
  const id = useId();

  return (
    <section aria-labelledby={id} className="flex flex-col gap-[18px]">
      <h2 id={id} className="title-part">
        {title}
      </h2>
      {children}
    </section>
  );
}
