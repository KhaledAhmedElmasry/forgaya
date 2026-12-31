import { type ComponentProps, type ReactNode, useId } from 'react';

type PartProps = Omit<ComponentProps<'div'>, 'className' | 'title'> & {
  title: string;
};

/** A part of the one block of Settings: its name on the left, and its rows beside it. */
export function Part({ title, ...rows }: PartProps) {
  const id = useId();

  return (
    <section
      aria-labelledby={id}
      className="grid gap-x-10 gap-y-4 border-line/70 border-t px-7 py-[26px] first:border-t-0 lg:grid-cols-[230px_minmax(0,1fr)]"
    >
      <h2 id={id} className="title-part">
        {title}
      </h2>
      <div
        {...rows}
        className="flex min-w-0 flex-col gap-[22px] rounded-poster outline-offset-8"
      />
    </section>
  );
}

type RowProps = {
  name?: string;
  /** What it is set to, or what it is for. */
  children: ReactNode;
  /** What can be done with it. All of them end on the same line at the right. */
  action?: ReactNode;
};

/** One thing in a part, and what can be done with it. */
export function Row({ name, children, action }: RowProps) {
  return (
    <div data-row className="flex items-center justify-between gap-8">
      <div className="flex min-w-0 flex-col items-start gap-1">
        {name !== undefined && <h3 className="font-bold">{name}</h3>}
        {children}
      </div>
      {action && (
        <div
          data-action
          className="flex shrink-0 items-center gap-5 [--button-width:192px]"
        >
          {action}
        </div>
      )}
    </div>
  );
}
