import { useRef } from 'react';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';
import { Icon } from '@/shared/ui/Icon';

type SearchBarProps = {
  text: string;
  onType: (text: string) => void;
};

/**
 * Finds the titles of the viewer. The first letter opens the search, and
 * without letters the page before it is back. While there are no titles it is not there.
 */
export function SearchBar({ text, onType }: SearchBarProps) {
  const { t } = useText();
  const library = useSavedLibrary();
  const box = useRef<HTMLInputElement>(null);

  if (!library || library.movies.length + library.series.length === 0) {
    return null;
  }

  const clear = () => {
    onType('');
    box.current?.focus();
  };
  return (
    <search className="absolute top-[30px] right-10 z-20 w-[clamp(336px,33%,380px)]">
      <span className="pointer-events-none absolute inset-y-0 left-[18px] z-10 flex items-center text-text/80">
        <Icon name="search" size={18} />
      </span>
      <input
        ref={box}
        type="search"
        autoComplete="off"
        spellCheck={false}
        aria-label={t('search.label')}
        placeholder={t('search.label')}
        value={text}
        onChange={(event) => onType(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === 'Escape' && text !== '') {
            event.preventDefault();
            clear();
          }
        }}
        className="glass h-12 w-full rounded-full pr-12 pl-12 text-text [--glass-depth:42%] placeholder:text-text/75 hover:brightness-115 [&::-webkit-search-cancel-button]:hidden"
      />
      {text !== '' && (
        <button
          type="button"
          aria-label={t('search.clear')}
          onClick={clear}
          className="presses absolute inset-y-0 right-1.5 z-10 my-auto flex size-9 items-center justify-center rounded-full text-text/80 hover:text-text"
        >
          <Icon name="close" size={18} />
        </button>
      )}
    </search>
  );
}
