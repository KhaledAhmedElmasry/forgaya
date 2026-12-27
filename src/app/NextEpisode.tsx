import { episodeAt, usePlaceWords } from '@/shared/library/episodes';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { findTitle } from '@/shared/library/titles';
import { PlayButton } from '@/shared/playing/PlayButton';
import { usePlaying, usePlayingStore } from '@/shared/playing/PlayingContext';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Dialog } from '@/shared/ui/Dialog';

/** Offers the next episode over any page when one is finished. It never starts it. */
export function NextEpisode() {
  const { t } = useText();
  const library = useSavedLibrary();
  const place = usePlaceWords();
  const { closeNext } = usePlayingStore();
  const next = usePlaying((state) => state.next);

  if (!library || next === null || next.episode === null) {
    return null;
  }
  const series = findTitle(library, next.title);
  if (series === undefined || !('seasons' in series)) {
    return null;
  }
  const episode = episodeAt(series, next.episode);
  if (episode === undefined) {
    return null;
  }

  const { title, watch, versions } = episode;
  const where = place.short(next.episode.season, episode);
  return (
    <Dialog title={t('playing.nextEpisode')} onClose={closeNext}>
      <p className="mt-4 font-bold text-2xl wrap-anywhere">{series.title}</p>
      <p className="mt-1 text-info wrap-anywhere">
        {title === null ? where : t('episode.withTitle', { episode: where, title })}
      </p>
      <div className="mt-6 flex flex-wrap items-center gap-4">
        <PlayButton video={next} watch={watch} versions={versions}>
          {watch.position === null ? t('play.play') : t('play.continue')}
        </PlayButton>
        <Button look="second" onClick={closeNext}>
          {t('playing.close')}
        </Button>
      </div>
    </Dialog>
  );
}
