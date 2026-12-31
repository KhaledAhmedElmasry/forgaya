import { useState } from 'react';
import type { Title } from '@/shared/bridge/library';
import type { Stage } from '@/shared/ui/Hero';
import { useKept } from '@/shared/visits/visit';
import { linkToTitle } from '../titles';

/** More dots than these would say nothing about where the viewer is. */
const MOST = 8;

/**
 * The ones that take turns. The one that shows can stop being offered, such as when it is
 * played, and stays in its place until the viewer moves on.
 */
export function onStage<Item>(offers: Item[], shown: Item | undefined, at: number) {
  const first = offers.slice(0, MOST);
  if (shown === undefined || first.includes(shown)) {
    return first;
  }
  const others = offers.filter((one) => one !== shown).slice(0, MOST - 1);
  return others.toSpliced(at, 0, shown);
}

type StageOf<Item> = {
  /** All that can show, also what is not offered. */
  all: Item[];
  /** The first one shows first. */
  offers: Item[];
  titleOf: (item: Item) => Title;
  /** The one that shows first also stays when others come before it. */
  isFixed?: boolean;
};

/** Which one of several titles is on the large picture, and how to get to the others. */
export function useStage<Item>(stage: StageOf<Item>): [Item | undefined, Stage] {
  const { all, offers, titleOf, isFixed = false } = stage;
  const linkOf = (item: Item) => linkToTitle(titleOf(item).key);
  const first = isFixed && offers[0] !== undefined ? linkOf(offers[0]) : null;
  const [kept, keep] = useKept('stage', { link: first, at: 0 });
  const [move, setMove] = useState<Stage['move']>({
    count: 0,
    isBack: false,
    last: null,
  });

  const chosen = all.find((item) => linkOf(item) === kept.link);
  const items = onStage(offers, chosen, kept.at);
  const at = chosen === undefined ? 0 : items.indexOf(chosen);
  return [
    items[at],
    {
      titles: items.map((item) => ({ id: linkOf(item), title: titleOf(item).title })),
      at,
      move,
      onMove: (to, isBack) => {
        const next = items[to];
        if (next !== undefined && to !== at) {
          keep({ link: linkOf(next), at: to });
          const last = items[at] ? titleOf(items[at]).backdrop : null;
          setMove({ count: move.count + 1, isBack, last });
        }
      },
    },
  ];
}
