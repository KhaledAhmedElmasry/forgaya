import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { findTitle } from '@/shared/library/titles';
import { nextOf } from '@/shared/playing/continueList';
import { PlayButton } from '@/shared/playing/PlayButton';
import { usePlaying, usePlayingStore } from '@/shared/playing/PlayingContext';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Dialog } from '@/shared/ui/Dialog';

/** Offers the next episode over any page when one is finished. It never starts it. */
export function NextEpisode() {
  const { t } = useText();
  const library = useSavedLibrary();
  const { closeNext } = usePlayingStore();
  const next = usePlaying((state) => state.next);

  if (!library || next === null || next.episode === null) {
    return null;
  }
  const series = findTitle(library, next.title);
  if (series === undefined || !('seasons' in series)) {
    return null;
  }
  const episode = nextOf({ ...series, next: next.episode });
  if (episode === undefined) {
    return null;
  }

  const { title, watch, versions } = episode;
  return (
    <Dialog title={t('playing.nextEpisode')} onClose={closeNext}>
      <p className="mt-4 font-bold text-2xl wrap-anywhere">{series.title}</p>
      <p className="mt-1 text-info wrap-anywhere">
        {title === null
          ? t('playing.place', next.episode)
          : t('playing.placeAndTitle', { ...next.episode, title })}
      </p>
      <div className="mt-6 flex flex-wrap items-center gap-4">
        <PlayButton video={next} watch={watch} versions={versions}>
          {watch.position === null ? t('playing.play') : t('playing.continue')}
        </PlayButton>
        <Button look="second" onClick={closeNext}>
          {t('playing.close')}
        </Button>
      </div>
    </Dialog>
  );
}
