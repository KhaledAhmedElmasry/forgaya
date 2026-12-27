import { useRef, useState } from 'react';
import type { Version, Watch } from '@/shared/bridge/library';
import type { VideoKey } from '@/shared/bridge/playing';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { CopyChoice } from './CopyChoice';
import { useIsOpen, usePlayingStore } from './PlayingContext';

type PlayButtonProps = {
  video: VideoKey;
  watch: Watch;
  versions: Version[];
  /** Such as `Play` or `Continue S2 E4`. */
  children: string;
};

type Asked = {
  video: VideoKey;
  versions: Version[];
  fromStart: boolean;
};

/**
 * Opens a video in VLC, where the viewer stopped. When there are several copies, it asks
 * which one first. Only going on opens the copy that was used before without asking.
 */
export function PlayButton({ video, watch, versions, children }: PlayButtonProps) {
  const { t } = useText();
  const { play } = usePlayingStore();
  const isOpen = useIsOpen(video);
  const button = useRef<HTMLButtonElement>(null);
  /**
   * What to play once a copy is chosen, or `null` when nothing is asked. A sync can give
   * the button another video meanwhile, and the question is still about this one.
   */
  const [asked, setAsked] = useState<Asked | null>(null);
  const isStarted = watch.position !== null;

  const start = (fromStart: boolean) => {
    const used = versions.find(({ path }) => path === watch.version);
    if (versions.length < 2) {
      play({ video, version: versions[0]?.path ?? null, fromStart });
    } else if (isStarted && !fromStart && used !== undefined) {
      play({ video, version: used.path, fromStart });
    } else {
      setAsked({ video, versions, fromStart });
    }
  };

  return (
    <span className="inline-flex flex-wrap items-center gap-x-4 gap-y-1">
      {/* Not `disabled`, because then the keyboard would lose its place. */}
      <Button
        ref={button}
        aria-disabled={isOpen}
        onClick={() => {
          if (!isOpen) {
            start(false);
          }
        }}
      >
        {isOpen ? t('playing.open') : children}
      </Button>
      {isStarted && !isOpen && (
        <button
          type="button"
          className="whitespace-nowrap rounded-control text-sm hover:text-main"
          onClick={() => {
            // This one goes away when the video opens.
            button.current?.focus();
            start(true);
          }}
        >
          {t('playing.fromStart')}
        </button>
      )}
      {asked !== null && (
        <CopyChoice
          versions={asked.versions}
          onClose={() => setAsked(null)}
          onChoose={({ path }) => {
            setAsked(null);
            play({ video: asked.video, version: path, fromStart: asked.fromStart });
          }}
        />
      )}
    </span>
  );
}
