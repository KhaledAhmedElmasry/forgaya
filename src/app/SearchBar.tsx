import { useRef } from 'react';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';
import { Icon } from '@/shared/ui/Icon';

export type SearchBarProps = {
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
    <search className="relative block animate-fade">
      <span className="pointer-events-none absolute inset-y-0 left-3.5 flex items-center text-quiet">
        <Icon name="search" size={20} />
      </span>
      <input
        ref={box}
        type="search"
        autoComplete="off"
        spellCheck={false}
        aria-label={t('search.label')}
        placeholder={t('search.title')}
        value={text}
        onChange={(event) => onType(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === 'Escape' && text !== '') {
            event.preventDefault();
            clear();
          }
        }}
        className="sunk h-11 w-full rounded-control pr-10 pl-[46px] placeholder:text-quiet hover:brightness-125"
      />
      {text !== '' && (
        <button
          type="button"
          aria-label={t('search.clear')}
          onClick={clear}
          className="presses absolute inset-y-0 right-1 my-auto flex size-9 items-center justify-center rounded-full text-quiet hover:text-text"
        >
          <Icon name="close" size={16} />
        </button>
      )}
    </search>
  );
}
