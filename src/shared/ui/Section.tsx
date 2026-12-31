import { type ReactNode, useId } from 'react';

type SectionProps = {
  title: string;
  /** The title stands beside its part and not over it, where the window is wide. */
  isBeside?: boolean;
  children: ReactNode;
};

/** A part of a page, with its own title. */
export function Section({ title, isBeside = false, children }: SectionProps) {
  const id = useId();

  return (
    <section
      aria-labelledby={id}
      className={
        isBeside
          ? 'grid gap-x-6 gap-y-[18px] xl:max-w-[1120px] xl:grid-cols-[200px_minmax(0,1fr)]'
          : 'flex flex-col gap-[18px]'
      }
    >
      <h2 id={id} className={`title-part ${isBeside ? 'xl:pt-6' : ''}`}>
        {title}
      </h2>
      {children}
    </section>
  );
}
