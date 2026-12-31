import { type ReactNode, useMemo } from 'react';
import type { Movie, Series } from '@/shared/bridge/library';
import { useText } from '@/shared/text';
import { ButtonLink } from '@/shared/ui/Button';
import { Hero } from '@/shared/ui/Hero';
import { useKept } from '@/shared/visits/visit';
import { linkToTitle } from '../titles';
import { offersFrom, reasonFor } from './offers';
import { useStage } from './useStage';

type OnTopProps<Title> = {
  titles: Title[];
  factsOf: (title: Title) => string;
  /** The button that plays it. */
  playOf: (title: Title) => ReactNode;
};

/** Offers a few titles of the shelf to watch, one at a time. */
export function OnTop<Title extends Movie | Series>(props: OnTopProps<Title>) {
  const { titles, factsOf, playOf } = props;
  const { t } = useText();
  const [seed] = useKept('offers', Math.random());
  const offers = useMemo(() => offersFrom(titles, seed), [titles, seed]);
  const [title, stage] = useStage({
    all: titles,
    offers,
    titleOf: (one) => one,
    isFixed: true,
  });

  if (title === undefined) {
    return null;
  }
  return (
    <Hero
      title={title.title}
      text={[t(`shelf.${reasonFor(title)}`), factsOf(title)].filter(Boolean).join(', ')}
      overview={title.overview}
      picture={title.backdrop}
      stage={stage}
    >
      {playOf(title)}
      <ButtonLink look="glass" to={linkToTitle(title.key)}>
        {t('home.details')}
      </ButtonLink>
    </Hero>
  );
}
