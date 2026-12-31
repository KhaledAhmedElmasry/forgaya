import { type ReactNode, useId } from 'react';
import { BigPicture, SoftPicture } from './BigPicture';

/** The title that comes after this one. */
export type NextHero = {
  /** Says what a press on it does. */
  label: string;
  picture: string | null;
  onPress: () => void;
};

type HeroProps = {
  title: string;
  text: string;
  /** What it is about, when there is more room. */
  overview?: string | null;
  picture: string | null;
  /** It is what the page is about, and not only its first part. */
  isPage?: boolean;
  next?: NextHero | undefined;
  /** How often the viewer pressed the next one. Each press moves one in. */
  presses?: number;
  /** What to press. */
  children?: ReactNode;
};

/** One title on a large picture, at the top of a page. The next one looks in beside it. */
export function Hero(props: HeroProps) {
  const {
    title,
    text,
    overview = null,
    picture,
    isPage = false,
    next,
    presses = 0,
    children,
  } = props;
  const id = useId();
  const Title = isPage ? 'h1' : 'h2';

  return (
    // It goes on to both edges of the page, so its shadow is not cut and the next one is.
    <div
      className={`-mr-5 -ml-6 flex shrink-0 gap-6 overflow-x-clip pl-6 ${isPage ? 'min-h-[clamp(320px,54vh,620px)]' : 'min-h-[clamp(300px,46vh,520px)]'}`}
    >
      <SoftPicture file={picture} />
      <section
        key={presses}
        aria-labelledby={id}
        className={`framed flex min-w-0 flex-1 flex-col justify-end rounded-stage bg-surface ${next ? '' : 'mr-5'} ${presses > 0 ? 'animate-stage' : ''}`}
      >
        <BigPicture file={picture} />
        <span aria-hidden="true" className="absolute inset-0 shade" />
        <div className="relative z-10 px-[clamp(28px,3.4vw,44px)] py-[clamp(26px,3.2vw,42px)]">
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
      {next && (
        <button
          type="button"
          aria-label={next.label}
          title={next.label}
          onClick={next.onPress}
          className="group w-[clamp(64px,10vw,136px)] shrink-0"
        >
          <span className="framed block h-full rounded-l-stage bg-surface">
            <BigPicture file={next.picture} />
            <span
              aria-hidden="true"
              className="absolute inset-0 bg-deep/45 transition-opacity group-hover:opacity-40"
            />
          </span>
        </button>
      )}
    </div>
  );
}
