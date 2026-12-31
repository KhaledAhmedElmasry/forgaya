import { useRef } from 'react';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Icon } from '@/shared/ui/Icon';
import { type Playable, usePlay } from './usePlay';

type PlayButtonProps = Playable & {
  /** Such as `Play` or `Continue S2 E4`. */
  children: string;
};

/** Opens a video in VLC, and says so until it is closed. */
export function PlayButton({ children, ...video }: PlayButtonProps) {
  const { t } = useText();
  const { isOpen, isStarted, play, question } = usePlay(video);
  const button = useRef<HTMLButtonElement>(null);

  return (
    // The buttons beside it stand in one row with it, and what is only words comes last.
    <span className="contents">
      {/* Not `disabled`, because then the keyboard would lose its place. */}
      <Button ref={button} aria-disabled={isOpen} onClick={() => play()}>
        {isOpen ? (
          t('playing.open')
        ) : (
          <>
            <Icon name="play" size={18} />
            {children}
          </>
        )}
      </Button>
      {isStarted && !isOpen && (
        <button
          type="button"
          className="order-1 ml-2 whitespace-nowrap rounded-control underline-offset-4 hover:underline"
          onClick={() => {
            // This one goes away when the video opens.
            button.current?.focus();
            play({ fromStart: true });
          }}
        >
          {t('playing.fromStart')}
        </button>
      )}
      {question}
    </span>
  );
}
