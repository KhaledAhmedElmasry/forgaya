import { type KeyboardEvent, useId, useLayoutEffect, useRef, useState } from 'react';
import { type Findable, findTyped } from './findTyped';
import { Icon } from './Icon';
import { useListRoom } from './useListRoom';

export type Option<Id> = Findable & {
  id: Id;
  /** Stands beside the name. */
  facts?: string;
  /** There is little to find behind it. */
  isQuiet?: boolean;
};

type ChoiceProps<Id> = {
  /** What is chosen here. */
  label: string;
  options: Option<Id>[];
  chosen: Id;
  onChoose: (id: Id) => void;
  /** The list ends where the button ends, and not where it begins. */
  isAtEnd?: boolean;
};

/** Letters that come sooner after each other than this, in milliseconds, are one word. */
const ONE_WORD = 700;

/**
 * A drop-down list. The list of the system itself would open in the colors
 * of the system. The keyboard stays on the button, as it does there.
 */
export function Choice<Id extends string | number>(props: ChoiceProps<Id>) {
  const { label, options, chosen: chosenId, onChoose, isAtEnd = false } = props;
  const id = useId();
  const button = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const typed = useRef({ letters: '', at: 0 });
  /** The place in the list that the keyboard or the mouse is on, or `null` when closed. */
  const [current, setCurrent] = useState<number | null>(null);
  const isOpen = current !== null;
  const { isAbove, height } = useListRoom(button, list, isOpen);

  // biome-ignore lint/correctness/useExhaustiveDependencies: with another height, less of the list can show
  useLayoutEffect(() => {
    if (current !== null) {
      showInList(list.current, current);
    }
  }, [current, height]);

  const chosen = Math.max(
    0,
    options.findIndex(({ id }) => id === chosenId),
  );
  const last = options.length - 1;
  const close = () => setCurrent(null);
  const choose = (index: number) => {
    close();
    const option = options[index];
    if (option !== undefined && option.id !== chosenId) {
      onChoose(option.id);
    }
  };

  const goToLetters = (letter: string) => {
    const { letters, at } = typed.current;
    const now = Date.now();
    const word = now - at < ONE_WORD ? letters + letter : letter;
    typed.current = { letters: word, at: now };
    setCurrent(findTyped(word, options, current ?? chosen) ?? current ?? chosen);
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
        aria-label={label}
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
        className="raised presses flex h-[46px] items-center gap-3 rounded-full pr-4 pl-5 font-bold hover:brightness-115"
      >
        {options[chosen]?.name}
        <Icon name="down" size={18} />
      </button>
      {isOpen && (
        <ul
          ref={list}
          id={`${id}-list`}
          // biome-ignore lint/a11y/noNoninteractiveElementToInteractiveRole: it is one, for the keyboard is on its button
          role="listbox"
          aria-label={label}
          // The keyboard stays on the button.
          onMouseDown={(event) => event.preventDefault()}
          style={{ maxHeight: height }}
          className={`glass absolute [--glass-depth:66%] w-max min-w-full animate-pop overflow-y-auto rounded-item p-2 ${isAtEnd ? 'right-0' : 'left-0'} ${isAbove ? 'bottom-[calc(100%+8px)]' : 'top-[calc(100%+8px)]'}`}
        >
          {options.map(({ id: key, name, facts, isQuiet }, index) => (
            // biome-ignore lint/a11y/useKeyWithClickEvents: the button has the keyboard
            <li
              key={key}
              id={`${id}-${index}`}
              // biome-ignore lint/a11y/noNoninteractiveElementToInteractiveRole: it is one, in a list box
              role="option"
              tabIndex={-1}
              aria-selected={index === chosen}
              data-current={index === current || undefined}
              onPointerMove={() => setCurrent(index)}
              onClick={() => choose(index)}
              className="flex items-baseline justify-between gap-10 whitespace-nowrap rounded-picture px-4 py-2 not-aria-selected:data-current:bg-text/12 aria-selected:chosen aria-selected:font-bold"
            >
              <span className={isQuiet && index !== chosen ? 'text-quiet' : ''}>
                {name}
              </span>
              {facts !== undefined && (
                <>
                  <span className="sr-only">, </span>
                  <span className="font-normal text-sm tabular-nums">{facts}</span>
                </>
              )}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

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
