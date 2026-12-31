import { type ReactNode, useMemo } from 'react';
import { useText } from '@/shared/text';
import { Choice } from '@/shared/ui/Choice';
import { Tabs } from '@/shared/ui/Tabs';
import { useKept } from '@/shared/visits/visit';
import { LongGrid } from '../cards/LongGrid';
import {
  inOrderOf,
  type OnShelf,
  ORDERS,
  type Order,
  PARTS,
  type Part,
  partOf,
} from './shelfOrder';

type TitleShelfProps<Card> = {
  title: string;
  /** By name. */
  shelf: OnShelf<Card>[];
  children: (card: Card) => ReactNode;
};

/** All the movies or series, in parts and in the order that the viewer chooses. */
export function TitleShelf<Card>({ title, shelf, children }: TitleShelfProps<Card>) {
  const { t } = useText();
  const [part, showPart] = useKept<Part>('part', 'all');
  const [order, putInOrder] = useKept<Order>('order', 'newest');
  const shown = useMemo(
    () => partOf(inOrderOf(shelf, order), part),
    [shelf, order, part],
  );

  const tabs = PARTS.map((id) => ({
    id,
    name: t(`shelf.${id}`),
    count: partOf(shelf, id).length,
  }));
  return (
    <>
      <div className="flex flex-wrap items-center gap-x-3.5 gap-y-4 min-[1100px]:gap-x-6">
        <h1 className="title-box mr-auto">{title}</h1>
        <Tabs
          label={t('shelf.show')}
          tabs={tabs.filter(({ id, count }) => id !== 'sets' || count > 0)}
          chosen={part}
          onChoose={showPart}
        />
        <Choice
          label={t('shelf.order')}
          options={ORDERS.map((id) => ({ id, name: t(`shelf.${id}`) }))}
          chosen={order}
          onChoose={putInOrder}
          isAtEnd
        />
      </div>
      {shown.length === 0 ? (
        <p className="sunk rounded-item px-6 py-5">{t('shelf.empty')}</p>
      ) : (
        <LongGrid label={title} items={shown}>
          {({ id, card }) => <li key={id}>{children(card)}</li>}
        </LongGrid>
      )}
    </>
  );
}
