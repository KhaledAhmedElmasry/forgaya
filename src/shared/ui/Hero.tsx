import { type ReactNode, useId } from 'react';
import { useText } from '../text';
import { BigPicture, SoftPicture } from './BigPicture';
import { Icon } from './Icon';

/** The titles that take turns on the large picture. */
export type Stage = {
  titles: { id: string; title: string }[];
  /** The place of the one that shows. */
  at: number;
  /** Each move brings one in, from the side it stood on, over the picture that was there. */
  move: { count: number; isBack: boolean; last: string | null };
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

const NO_MOVE: Stage['move'] = { count: 0, isBack: false, last: null };

/**
 * One title on a large picture, at the top of a page. When several take turns, the way to the
 * others is inside the picture: an arrow in the margin of each side, and a dot for each title.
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
  const ways = stage !== undefined && stage.titles.length > 1 ? stage : null;
  const move = stage?.move ?? NO_MOVE;
  const arrives = move.isBack ? 'animate-stage-back' : 'animate-stage';

  return (
    <section
      aria-labelledby={id}
      data-stage={ways ? true : undefined}
      className={`framed group flex shrink-0 rounded-stage bg-surface ${isPage ? 'min-h-[clamp(320px,54vh,620px)]' : 'min-h-[clamp(300px,46vh,520px)]'}`}
    >
      <SoftPicture file={picture} />
      {/* The next picture comes in over the last one, which stays still under it. */}
      {move.last !== null && <BigPicture file={move.last} isStill />}
      <BigPicture file={picture} />
      <span aria-hidden="true" className="absolute inset-0 shade" />
      <div
        key={move.count}
        className={`relative flex min-w-0 flex-1 flex-col justify-end ${move.count === 0 ? '' : arrives}`}
      >
        <div
          data-words
          className={`relative z-10 ${ways ? 'px-[72px] pt-[clamp(26px,3.2vw,42px)] pb-[72px]' : 'px-[clamp(36px,3.4vw,44px)] py-[clamp(26px,3.2vw,42px)]'}`}
        >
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
      </div>
      {ways && <Ways stage={ways} />}
    </section>
  );
}

type StageProps = {
  stage: Stage;
};

/** They go round, so none of them ends anywhere. */
function Ways({ stage }: StageProps) {
  const { titles, at, onMove } = stage;
  const last = titles.length - 1;
  const before = at === 0 ? last : at - 1;
  const next = at === last ? 0 : at + 1;

  return (
    <>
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
      <Dots stage={stage} />
    </>
  );
}

type ArrowProps = {
  icon: 'back' | 'next';
  title: string | undefined;
  onPress: () => void;
};

/** It stands in the margin of the picture, where no word goes. */
function Arrow({ icon, title, onPress }: ArrowProps) {
  const { t } = useText();
  const words = t(icon === 'back' ? 'stage.before' : 'stage.next', { title });

  return (
    <button
      type="button"
      aria-label={words}
      title={words}
      onClick={onPress}
      className={`stage-way presses-little -translate-y-1/2 absolute top-1/2 z-20 grid h-[72px] w-9 place-items-center rounded-item ${icon === 'back' ? 'left-3.5' : 'right-3.5'}`}
    >
      <Icon name={icon} size={24} />
    </button>
  );
}

/** One for each title. The keyboard stops here once, and its arrows move them. */
function Dots({ stage: { titles, at, onMove } }: StageProps) {
  const { t } = useText();
  const group = useId();

  return (
    <fieldset className="stage-way -translate-x-1/2 absolute bottom-[18px] left-1/2 z-20 flex rounded-full px-2">
      <legend className="sr-only">{t('stage.label')}</legend>
      {titles.map(({ id, title }, index) => (
        <label
          key={id}
          title={title}
          className="group/dot grid h-7 w-5 place-items-center rounded-full has-focus-visible:outline-2 has-focus-visible:outline-text"
        >
          <input
            type="radio"
            name={group}
            aria-label={title}
            checked={index === at}
            onChange={() => onMove(index, index < at)}
            className="peer sr-only"
          />
          <span className="size-2 rounded-full bg-text/45 transition-[background-color,scale] duration-200 group-hover/dot:bg-text/80 peer-checked:scale-115 peer-checked:bg-text" />
        </label>
      ))}
    </fieldset>
  );
}
