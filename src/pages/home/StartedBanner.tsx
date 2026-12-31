import type { Position } from '@/shared/bridge/library';
import { usePlaceWords } from '@/shared/library/episodes';
import { useStage } from '@/shared/library/shelf/useStage';
import { linkToTitle } from '@/shared/library/titles';
import { clock } from '@/shared/library/useTimeWords';
import type { Started } from '@/shared/playing/continueList';
import { PlayButton } from '@/shared/playing/PlayButton';
import { useIsOpen } from '@/shared/playing/PlayingContext';
import { useText } from '@/shared/text';
import { ButtonLink } from '@/shared/ui/Button';
import { Hero, type Stage } from '@/shared/ui/Hero';

type StartedBannerProps = {
  /** The one that was played last comes first. There is at least one. */
  started: Started[];
};

const titleOf = ({ title }: Started) => title;

/** Goes on with what the viewer played last, or with another one that they started. */
export function StartedBanner({ started }: StartedBannerProps) {
  const [shown, stage] = useStage({ all: started, offers: started, titleOf });

  return shown && <Banner started={shown} stage={stage} />;
}

type BannerProps = {
  started: Started;
  stage: Stage;
};

function Banner({ started, stage }: BannerProps) {
  const { t } = useText();
  const { title, video, episode, watch } = started;
  const versions = episode ? episode.versions : 'versions' in title ? title.versions : [];

  return (
    <Hero
      isPage
      title={title.title}
      text={useWhere(started)}
      picture={title.backdrop}
      stage={stage}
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
