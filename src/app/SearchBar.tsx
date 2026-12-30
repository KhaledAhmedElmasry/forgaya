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
    <search className="relative mt-[30px] mr-10 mb-2">
      <span className="pointer-events-none absolute inset-y-0 left-[17px] flex items-center text-info">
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
        className="h-12 w-full rounded-item border border-line bg-surface transition-colors hover:border-info pr-12 pl-12 text-text placeholder:text-info [&::-webkit-search-cancel-button]:hidden"
      />
      {text !== '' && (
        <button
          type="button"
          aria-label={t('search.clear')}
          onClick={clear}
          className="presses absolute inset-y-0 right-2 my-auto flex size-9 items-center justify-center rounded-control text-info hover:text-text"
        >
          <Icon name="close" size={18} />
        </button>
      )}
    </search>
  );
}
