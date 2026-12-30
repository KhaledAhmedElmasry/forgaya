type HowFarProps = {
  done: number;
  all: number;
  /** Says the same in words. */
  children: string;
};

/** How much of a title is watched. */
export function HowFar({ done, all, children }: HowFarProps) {
  return (
    <div className="mt-4 flex items-center gap-4">
      <span
        aria-hidden="true"
        className="block h-2 max-w-[420px] flex-1 overflow-hidden rounded-full bg-line/60"
      >
        <span
          className="block h-full rounded-full bg-main"
          style={{ width: `${(done / all) * 100}%` }}
        />
      </span>
      <p className="shrink-0 text-info text-[15px]">{children}</p>
    </div>
  );
}
