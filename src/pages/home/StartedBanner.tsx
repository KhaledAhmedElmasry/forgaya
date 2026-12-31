import { useState } from 'react';
import type { Position } from '@/shared/bridge/library';
import { usePlaceWords } from '@/shared/library/episodes';
import { linkToTitle } from '@/shared/library/titles';
import { clock } from '@/shared/library/useTimeWords';
import type { Started } from '@/shared/playing/continueList';
import { PlayButton } from '@/shared/playing/PlayButton';
import { useIsOpen } from '@/shared/playing/PlayingContext';
import { useText } from '@/shared/text';
import { ButtonLink } from '@/shared/ui/Button';
import { Hero, type NextHero } from '@/shared/ui/Hero';

type StartedBannerProps = {
  /** The one that was played last comes first. There is at least one. */
  started: Started[];
};

/** Goes on with what the viewer played last, or with the next one that they started. */
export function StartedBanner({ started }: StartedBannerProps) {
  const { t } = useText();
  const [{ chosen, presses }, change] = useState({ chosen: '', presses: 0 });
  const at = Math.max(
    0,
    started.findIndex(({ title }) => linkToTitle(title.key) === chosen),
  );
  const shown = started[at];
  const next = started[(at + 1) % started.length];

  if (shown === undefined || next === undefined) {
    return null;
  }
  return (
    <Banner
      started={shown}
      presses={presses}
      next={
        next === shown
          ? undefined
          : {
              label: t('home.showNext', { title: next.title.title }),
              picture: next.title.backdrop,
              onPress: () =>
                change({ chosen: linkToTitle(next.title.key), presses: presses + 1 }),
            }
      }
    />
  );
}

type BannerProps = {
  started: Started;
  presses: number;
  next: NextHero | undefined;
};

function Banner({ started, presses, next }: BannerProps) {
  const { t } = useText();
  const { title, video, episode, watch } = started;
  const versions = episode ? episode.versions : 'versions' in title ? title.versions : [];

  return (
    <Hero
      isPage
      title={title.title}
      text={useWhere(started)}
      picture={title.backdrop}
      presses={presses}
      next={next}
    >
      <PlayButton video={video} watch={watch} versions={versions}>
        {t('play.continue')}
      </PlayButton>
      <ButtonLink look="glass" to={linkToTitle(title.key)}>
        {episode ? t('home.episodes') : t('home.details')}
      </ButtonLink>
    </Hero>
  );
}

/** `Season 2, episode 4. You stopped at 27:40.` */
function useWhere({ video, episode, watch }: Started) {
  const { t } = useText();
  const place = usePlaceWords();
  const isOpen = useIsOpen(video);
  const time = (position: Position) => clock(position.seconds);

  if (episode === null || video.episode === null) {
    if (isOpen) {
      return t('home.playing');
    }
    return watch.position ? t('home.stoppedAt', { time: time(watch.position) }) : '';
  }
  const words = place.long(video.episode.season, episode);
  if (isOpen) {
    return t('home.episodePlaying', { episode: words });
  }
  return watch.position
    ? t('home.episodeStopped', { episode: words, time: time(watch.position) })
    : t('home.episodeNext', { episode: words });
}
