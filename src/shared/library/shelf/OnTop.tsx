import { type ReactNode, useMemo } from 'react';
import type { Movie, Series } from '@/shared/bridge/library';
import { useText } from '@/shared/text';
import { Button, ButtonLink } from '@/shared/ui/Button';
import { Hero } from '@/shared/ui/Hero';
import { Icon } from '@/shared/ui/Icon';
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
  const title = titles.find(({ key }) => linkToTitle(key) === chosen) ?? first;

  if (title === undefined) {
    return null;
  }
  const next = offers[(offers.indexOf(title) + 1) % offers.length];
  return (
    <Hero
      label={t(`shelf.${reasonFor(title)}`)}
      title={title.title}
      text={factsOf(title)}
      overview={title.overview}
      picture={title.backdrop}
    >
      {playOf(title)}
      <ButtonLink look="glass" to={linkToTitle(title.key)}>
        {t('home.details')}
      </ButtonLink>
      {next !== undefined && next !== title && (
        <Button look="glass" onClick={() => choose(linkToTitle(next.key))}>
          <Icon name="again" size={18} />
          {t('shelf.another')}
        </Button>
      )}
    </Hero>
  );
}
