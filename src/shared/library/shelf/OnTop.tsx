import { type ReactNode, useMemo, useState } from 'react';
import type { Movie, Series } from '@/shared/bridge/library';
import { useText } from '@/shared/text';
import { ButtonLink } from '@/shared/ui/Button';
import { Hero } from '@/shared/ui/Hero';
import { useKept } from '@/shared/visits/visit';
import { linkToTitle } from '../titles';
import { offersFrom, reasonFor } from './offers';

type OnTopProps<Title> = {
  titles: Title[];
  factsOf: (title: Title) => string;
  /** The button that plays it. */
  playOf: (title: Title) => ReactNode;
};

/** Offers one title of the shelf to watch, and another one when the viewer asks. */
export function OnTop<Title extends Movie | Series>(props: OnTopProps<Title>) {
  const { titles, factsOf, playOf } = props;
  const { t } = useText();
  const [seed] = useKept('offers', Math.random());
  const offers = useMemo(() => offersFrom(titles, seed), [titles, seed]);
  const [first] = offers;
  // It stays when it is played or marked, though it would not be offered then.
  const [chosen, choose] = useKept('offer', first && linkToTitle(first.key));
  const [presses, setPresses] = useState(0);
  const title = titles.find(({ key }) => linkToTitle(key) === chosen) ?? first;

  if (title === undefined) {
    return null;
  }
  const next = offers[(offers.indexOf(title) + 1) % offers.length];
  return (
    <Hero
      title={title.title}
      text={[t(`shelf.${reasonFor(title)}`), factsOf(title)].filter(Boolean).join(', ')}
      overview={title.overview}
      picture={title.backdrop}
      presses={presses}
      next={
        next === undefined || next === title
          ? undefined
          : {
              label: t('shelf.another'),
              picture: next.backdrop,
              onPress: () => {
                setPresses(presses + 1);
                choose(linkToTitle(next.key));
              },
            }
      }
    >
      {playOf(title)}
      <ButtonLink look="glass" to={linkToTitle(title.key)}>
        {t('home.details')}
      </ButtonLink>
    </Hero>
  );
}
