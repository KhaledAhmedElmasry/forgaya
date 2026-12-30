import type { ReactNode } from 'react';

type PageProps = {
  title: string;
  /** Leads to the page above, right under the title of this one. */
  back?: ReactNode;
  children: ReactNode;
};

export function Page({ title, back, children }: PageProps) {
  return (
    <div className="flex min-h-full flex-col gap-6">
      <h1
        dir="auto"
        className="text-left font-bold text-[42px] leading-[1.15] tracking-[-0.02em] wrap-anywhere [search~main_&]:mr-[clamp(350px,calc(33%+20px),400px)]"
      >
        {title}
      </h1>
      {back && <p className="-mt-4">{back}</p>}
      {children}
    </div>
  );
}
