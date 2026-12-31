import { type ReactNode, useId } from 'react';
import { useText } from '../text';
import { BigPicture, SoftPicture } from './BigPicture';
import { Icon } from './Icon';

/** The titles that take turns on the large picture. */
export type Stage = {
  titles: { id: string; title: string; picture: string | null }[];
  /** The place of the one that shows. */
  at: number;
  /** How often the viewer moved. Each move brings one in, from the side it stood on. */
  move: { count: number; isBack: boolean };
  onMove: (to: number, isBack: boolean) => void;
};

type HeroProps = {
  title: string;
  text: string;
  /** What it is about, when there is more room. */
  overview?: string | null;
  picture: string | null;
  /** It is what the page is about, and not only its first part. */
  isPage?: boolean;
  /** With one title in it, or without it, there is nothing to move to. */
  stage?: Stage | undefined;
  /** What to press. */
  children?: ReactNode;
};

/**
 * One title on a large picture, at the top of a page. When several take turns, there are
 * arrows on both sides of it, the next one beside it, and a dot for each under it.
 */
export function Hero(props: HeroProps) {
  const {
    title,
    text,
    overview = null,
    picture,
    isPage = false,
    stage,
    children,
  } = props;
  const id = useId();
  const Title = isPage ? 'h1' : 'h2';
  const hasOthers = stage !== undefined && stage.titles.length > 1;
  const move = stage?.move ?? { count: 0, isBack: false };

  return (
    <div className="flex shrink-0 flex-col gap-2 [--next:clamp(64px,10vw,136px)]">
      <SoftPicture file={picture} />
      <div
        className={`relative flex gap-6 ${isPage ? 'min-h-[clamp(320px,54vh,620px)]' : 'min-h-[clamp(300px,46vh,520px)]'}`}
      >
        <section
          key={move.count}
          aria-labelledby={id}
          className={`framed flex min-w-0 flex-1 flex-col justify-end rounded-stage bg-surface ${move.count === 0 ? '' : move.isBack ? 'animate-stage-back' : 'animate-stage'}`}
        >
          <BigPicture file={picture} />
          <span aria-hidden="true" className="absolute inset-0 shade" />
          <div className="relative z-10 px-[clamp(36px,3.4vw,44px)] py-[clamp(26px,3.2vw,42px)]">
            <Title
              id={id}
              dir="auto"
              className="title-stage line-clamp-2 max-w-[min(900px,76%)] pb-[0.12em] text-left wrap-anywhere"
            >
              {title}
            </Title>
            {text !== '' && <p className="mt-2 text-balance text-lg">{text}</p>}
            {overview !== null && (
              <p
                dir="auto"
                className="mt-2 line-clamp-2 max-w-[560px] text-left text-pretty"
              >
                {overview}
              </p>
            )}
            {children && (
              <div className="mt-6 flex flex-wrap items-center gap-3 [--button-height:50px]">
                {children}
              </div>
            )}
          </div>
        </section>
        {hasOthers && <Ways stage={stage} />}
      </div>
      {hasOthers && <Dots stage={stage} />}
    </div>
  );
}

type StageProps = {
  stage: Stage;
};

/** The arrows, and the next picture. They go round, so none of them ends anywhere. */
function Ways({ stage: { titles, at, onMove } }: StageProps) {
  const last = titles.length - 1;
  const before = at === 0 ? last : at - 1;
  const next = at === last ? 0 : at + 1;

  return (
    <>
      {/* The arrow to the right does the same, and has the name for a screen reader. */}
      <button
        type="button"
        aria-hidden="true"
        tabIndex={-1}
        onClick={() => onMove(next, false)}
        className="group w-[var(--next)] shrink-0"
      >
        <span className="framed block h-full rounded-stage bg-surface">
          <BigPicture file={titles[next]?.picture ?? null} />
          <span
            aria-hidden="true"
            className="absolute inset-0 bg-deep/45 transition-opacity group-hover:opacity-40"
          />
        </span>
      </button>
      <Arrow
        icon="back"
        title={titles[before]?.title}
        onPress={() => onMove(before, true)}
      />
      <Arrow
        icon="next"
        title={titles[next]?.title}
        onPress={() => onMove(next, false)}
      />
    </>
  );
}

type ArrowProps = {
  icon: 'back' | 'next';
  title: string | undefined;
  onPress: () => void;
};

/** It stands on the edge of the card, so no word of the card is under it. */
function Arrow({ icon, title, onPress }: ArrowProps) {
  const { t } = useText();
  const words = t(icon === 'back' ? 'stage.before' : 'stage.next', { title });

  return (
    <button
      type="button"
      aria-label={words}
      title={words}
      onClick={onPress}
      className={`glass presses -translate-y-1/2 absolute top-1/2 z-20 grid size-11 place-items-center rounded-full [--glass-depth:72%] hover:brightness-130 ${icon === 'back' ? '-left-[22px]' : 'right-[calc(var(--next)+2px)]'}`}
    >
      <Icon name={icon} size={20} />
    </button>
  );
}

/** One for each title. The keyboard stops here once, and its arrows move them. */
function Dots({ stage: { titles, at, onMove } }: StageProps) {
  const { t } = useText();
  const group = useId();

  return (
    <fieldset className="mr-[calc(var(--next)+24px)] -mb-2 flex justify-center">
      <legend className="sr-only">{t('stage.label')}</legend>
      {titles.map(({ id, title }, index) => (
        <label
          key={id}
          title={title}
          className="group grid h-7 min-w-6 px-1 place-items-center rounded-full has-focus-visible:outline-2 has-focus-visible:outline-text"
        >
          <input
            type="radio"
            name={group}
            aria-label={title}
            checked={index === at}
            onChange={() => onMove(index, index < at)}
            className="peer sr-only"
          />
          <span className="h-2 w-2 rounded-full bg-text/35 transition-[width,background-color] duration-200 group-hover:bg-text/70 peer-checked:w-6 peer-checked:bg-text" />
        </label>
      ))}
    </fieldset>
  );
}
