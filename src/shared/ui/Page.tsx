import type { ReactNode } from 'react';

type PageProps = {
  title: string;
  /** Leads to the page above, right under the title of this one. */
  back?: ReactNode;
  /** What can be done with all of the page, beside its title. */
  actions?: ReactNode;
  children: ReactNode;
};

export function Page({ title, back, actions, children }: PageProps) {
  return (
    <div className="flex min-h-full flex-col gap-6">
      <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-4">
        <h1
          dir="auto"
          className="text-left font-bold text-[42px] leading-[1.15] tracking-[-0.02em] wrap-anywhere [search~main_&]:mr-[clamp(350px,calc(33%+20px),400px)]"
        >
          {title}
        </h1>
        {actions && <div className="flex flex-wrap gap-3.5">{actions}</div>}
      </div>
      {back && <p className="-mt-4">{back}</p>}
      {children}
    </div>
  );
}
