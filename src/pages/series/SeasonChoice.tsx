import { type KeyboardEvent, useId, useLayoutEffect, useRef, useState } from 'react';
import type { MissingSeason, Season } from '@/shared/bridge/library';
import { countEpisodes } from '@/shared/library/episodes';
import { useText } from '@/shared/text';
import { Icon } from '@/shared/ui/Icon';
import { findTyped } from './findTyped';
import { useRoom } from './useRoom';
import { useSeasonName } from './useSeasonName';

type SeasonChoiceProps = {
  /** With those that the viewer does not have. */
  seasons: Season[];
  missing: MissingSeason[];
  /** The season that shows. */
  open: Season;
  onChoose: (season: number) => void;
};

/** Letters that come sooner after each other than this, in milliseconds, are one word. */
const ONE_WORD = 700;

/**
 * A drop-down list of the seasons. The list of the system itself would open in the colors
 * of the system. The keyboard stays on the button, as it does there.
 */
export function SeasonChoice({ seasons, missing, open, onChoose }: SeasonChoiceProps) {
  const { t } = useText();
  const id = useId();
  const nameOf = useSeasonName();
  const factsOf = useFacts(missing);
  const button = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const typed = useRef({ letters: '', at: 0 });
  /** The place in the list that the keyboard or the mouse is on, or `null` when closed. */
  const [current, setCurrent] = useState<number | null>(null);
  const isOpen = current !== null;
  const { isAbove, height } = useRoom(button, list, isOpen);

  // biome-ignore lint/correctness/useExhaustiveDependencies: with another height, less of the list can show
  useLayoutEffect(() => {
    if (current !== null) {
      showInList(list.current, current);
    }
  }, [current, height]);

  const chosen = seasons.indexOf(open);
  const last = seasons.length - 1;
  const close = () => setCurrent(null);
  const choose = (index: number) => {
    close();
    const season = seasons[index];
    if (season !== undefined && season !== open) {
      onChoose(season.number);
    }
  };

  const goToLetters = (letter: string) => {
    const { letters, at } = typed.current;
    const now = Date.now();
    const word = now - at < ONE_WORD ? letters + letter : letter;
    typed.current = { letters: word, at: now };
    setCurrent(findTyped(word, seasons, current ?? chosen, nameOf) ?? current ?? chosen);
  };
  const isTyping = () =>
    typed.current.letters !== '' && Date.now() - typed.current.at < ONE_WORD;

  /** The answer is whether the key did something here. */
  const press = ({ key, ctrlKey, altKey, metaKey }: KeyboardEvent) => {
    if (ctrlKey || altKey || metaKey) {
      return false;
    }
    if (key.length === 1 && (key !== ' ' || isTyping())) {
      goToLetters(key);
      return true;
    }
    switch (key) {
      case 'Home':
        setCurrent(0);
        return true;
      case 'End':
        setCurrent(last);
        return true;
      case 'ArrowDown':
        setCurrent(current === null ? chosen : Math.min(current + 1, last));
        return true;
      case 'ArrowUp':
        setCurrent(current === null ? chosen : Math.max(current - 1, 0));
        return true;
      case 'Enter':
      case ' ':
        if (current === null) {
          setCurrent(chosen);
        } else {
          choose(current);
        }
        return true;
      case 'Escape':
        close();
        return isOpen;
      case 'Tab':
        if (current !== null) {
          choose(current);
        }
        return false;
      default:
        return false;
    }
  };

  return (
    <div className="relative z-10 self-start">
      <button
        ref={button}
        type="button"
        role="combobox"
        aria-label={t('series.seasons')}
        aria-haspopup="listbox"
        aria-expanded={isOpen}
        aria-controls={isOpen ? `${id}-list` : undefined}
        aria-activedescendant={isOpen ? `${id}-${current}` : undefined}
        onClick={() => setCurrent(isOpen ? null : chosen)}
        onKeyDown={(event) => {
          if (press(event)) {
            event.preventDefault();
          }
        }}
        onBlur={close}
        className="flex h-[42px] items-center gap-4 rounded-control border border-line bg-surface pr-3 pl-5 font-bold text-[17px] hover:bg-raised aria-expanded:bg-raised"
      >
        {nameOf(open)}
        <Icon name="down" size={18} />
      </button>
      {isOpen && (
        <ul
          ref={list}
          id={`${id}-list`}
          // biome-ignore lint/a11y/noNoninteractiveElementToInteractiveRole: it is one, for the keyboard is on its button
          role="listbox"
          aria-label={t('series.seasons')}
          // The keyboard stays on the button.
          onMouseDown={(event) => event.preventDefault()}
          style={{ maxHeight: height }}
          className={`absolute left-0 w-max animate-pop min-w-full overflow-y-auto rounded-item border border-line bg-surface p-1.5 ${isAbove ? 'bottom-[calc(100%+8px)]' : 'top-[calc(100%+8px)]'}`}
        >
          {seasons.map((season, index) => (
            // biome-ignore lint/a11y/useKeyWithClickEvents: the button has the keyboard
            <li
              key={season.number}
              id={`${id}-${index}`}
              // biome-ignore lint/a11y/noNoninteractiveElementToInteractiveRole: it is one, in a list box
              role="option"
              tabIndex={-1}
              aria-selected={index === chosen}
              data-current={index === current || undefined}
              onPointerMove={() => setCurrent(index)}
              onClick={() => choose(index)}
              className="flex items-baseline justify-between gap-10 whitespace-nowrap rounded-control px-4 py-2 aria-selected:font-bold data-current:bg-raised"
            >
              <span className={isMissing(season, missing) ? 'text-info' : ''}>
                {nameOf(season)}
              </span>
              <span className="sr-only">, </span>
              <span className="font-normal text-sm">{factsOf(season)}</span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

const isMissing = ({ number }: Season, missing: MissingSeason[]) =>
  missing.some((season) => season.isWhole && season.number === number);

/** Scrolls the list, and never the page, until all of this one shows. */
function showInList(list: HTMLElement | null, index: number) {
  const one = list?.children[index];
  if (!list || !(one instanceof HTMLElement)) {
    return;
  }
  const end = one.offsetTop + one.offsetHeight;
  if (one.offsetTop < list.scrollTop) {
    list.scrollTop = one.offsetTop;
  } else if (end > list.scrollTop + list.clientHeight) {
    list.scrollTop = end - list.clientHeight;
  }
}

/** `8 episodes, watched` */
function useFacts(missing: MissingSeason[]) {
  const { t } = useText();

  return ({ number, episodes, zips }: Season) => {
    const lacks = missing.find((season) => season.number === number);
    if (lacks?.isWhole) {
      return t('series.seasonMissing');
    }
    if (zips > 0) {
      return t('series.seasonZipped');
    }
    const count = countEpisodes(episodes);
    if (lacks) {
      return t('series.seasonEpisodesMissing', {
        episodes: count,
        missing: lacks.episodes.length,
      });
    }
    return episodes.every(({ watch }) => watch.watched)
      ? t('series.seasonWatched', { episodes: count })
      : t('count.episodes', { count });
  };
}
