import type { ReactNode } from 'react';
import { useFirstOnes } from '@/shared/visits/useFirstOnes';
import { CardGrid } from './CardGrid';

/** More than a large screen shows at once. */
const FIRST = 120;

type LongGridProps<Item> = {
  label: string;
  items: Item[];
  children: (item: Item) => ReactNode;
};

/** A shelf that can hold thousands. */
export function LongGrid<Item>({ label, items, children }: LongGridProps<Item>) {
  return <CardGrid label={label}>{useFirstOnes(items, FIRST).map(children)}</CardGrid>;
}
