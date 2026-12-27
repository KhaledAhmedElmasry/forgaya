import type { ReactNode } from 'react';

type PageProps = {
  title: string;
  children: ReactNode;
};

export function Page({ title, children }: PageProps) {
  return (
    <div className="flex min-h-full flex-col gap-6">
      <h1 className="font-bold text-[40px] leading-tight wrap-anywhere">{title}</h1>
      {children}
    </div>
  );
}
