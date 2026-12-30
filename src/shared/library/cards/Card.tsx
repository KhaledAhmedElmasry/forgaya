import { type ReactNode, useId } from 'react';
import { Link } from 'react-router';
import { useText } from '@/shared/text';
import { Icon } from '@/shared/ui/Icon';
import type { LinkState } from '@/shared/visits/visit';

/** The box that a poster fills. */
export const COVER =
  'lifts block overflow-hidden rounded-card border border-line bg-surface group-hover:border-main';

const FROM_SEARCH: LinkState = { isFromSearch: true };

type CardProps = {
  to: string;
  title: string;
  /** Stands under the title, and is part of the name of the card. */
  detail: string | number | null;
  isWatched: boolean;
  asksForHelp: boolean;
  /** The way back from its page then goes to the search. */
  isFromSearch: boolean;
  /** The picture. */
  children: ReactNode;
};

/** One title or set on the shelf. Pressing it opens its page. */
export function Card(props: CardProps) {
  const { to, title, detail, isWatched, asksForHelp, isFromSearch, children } = props;
  const id = useId();
  const watchedId = isWatched ? `${id}watched` : '';
  const helpId = asksForHelp ? `${id}help` : '';

  // The card has a name of its own, so a screen reader hears the notes by their `id`.
  return (
    <Link
      to={to}
      state={isFromSearch ? FROM_SEARCH : undefined}
      aria-label={detail === null ? title : `${title} ${detail}`}
      aria-describedby={`${watchedId} ${helpId}`.trim() || undefined}
      draggable={false}
      className="group block rounded-card"
    >
      <span className="relative block">
        {children}
        {isWatched && <Tick id={watchedId} />}
      </span>
      <Caption title={title}>{detail}</Caption>
      {asksForHelp && <HelpNote id={helpId} />}
    </Link>
  );
}

type NoteProps = {
  id: string;
};

function HelpNote({ id }: NoteProps) {
  const { t } = useText();

  return (
    <span id={id} className="block text-main text-sm">
      {t('help.needs')}
    </span>
  );
}

function Tick({ id }: NoteProps) {
  const { t } = useText();

  return (
    <span className="absolute top-2 right-2 flex size-[26px] items-center justify-center rounded-full bg-main text-deep">
      <Icon name="tick" size={18} />
      <span id={id} hidden>
        {t('play.watched')}
      </span>
    </span>
  );
}

type CaptionProps = {
  title: string;
  children: ReactNode;
};

/** The words under a poster. */
export function Caption({ title, children }: CaptionProps) {
  return (
    <>
      <span
        dir="auto"
        className="mt-2.5 line-clamp-2 text-left font-bold leading-snug wrap-anywhere"
      >
        {title}
      </span>
      {children !== null && (
        <span className="mt-0.5 block text-info text-sm">{children}</span>
      )}
    </>
  );
}
