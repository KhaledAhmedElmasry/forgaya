import { type ReactNode, useId } from 'react';
import { Link } from 'react-router';
import { Icon } from '@/shared/ui/Icon';
import { useRoom } from './useRoom';

const CARD = 168;
const GAP = 24;

type ShelfProps<Item> = {
  title: string;
  /** The page with all of them. */
  to: string;
  toLabel: string;
  items: Item[];
  keyOf: (item: Item) => string;
  children: (item: Item) => ReactNode;
};

/** One row of posters, as many as fit. The title leads to the rest. */
export function Shelf<Item>(props: ShelfProps<Item>) {
  const { title, to, toLabel, items, keyOf, children } = props;
  const id = useId();
  const { ref, room } = useRoom<HTMLUListElement>(CARD, GAP);

  return (
    <section aria-labelledby={id} className="flex flex-col gap-4">
      <Link
        to={to}
        aria-label={toLabel}
        draggable={false}
        className="group flex items-center gap-1.5 self-start rounded-control hover:text-main"
      >
        <h2 id={id} className="font-bold text-xl">
          {title}
        </h2>
        <span className="text-info group-hover:text-main">
          <Icon name="next" size={18} />
        </span>
      </Link>
      <ul
        ref={ref}
        className="grid"
        style={{ gap: GAP, gridTemplateColumns: `repeat(${room}, minmax(0, 1fr))` }}
      >
        {items.slice(0, room).map((item) => (
          <li key={keyOf(item)}>{children(item)}</li>
        ))}
      </ul>
    </section>
  );
}
