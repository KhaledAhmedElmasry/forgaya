import { type ReactNode, useId } from 'react';
import { BigPicture } from './BigPicture';

type HeroProps = {
  /** Why it stands here. */
  label?: string;
  title: string;
  text: string;
  /** What it is about, when there is more room. */
  overview?: string | null;
  picture: string | null;
  /** It is what the page is about, and not only its first part. */
  isPage?: boolean;
  /** What to press. */
  children?: ReactNode;
};

/** One title over the big picture at the top of a page. */
export function Hero(props: HeroProps) {
  const {
    label,
    title,
    text,
    overview = null,
    picture,
    isPage = false,
    children,
  } = props;
  const id = useId();
  const Title = isPage ? 'h1' : 'h2';

  return (
    <section
      aria-labelledby={id}
      className={`flex shrink-0 flex-col justify-end ${isPage ? 'min-h-[clamp(300px,57vh,680px)]' : 'min-h-[clamp(250px,40vh,480px)]'}`}
    >
      <BigPicture file={picture} />
      {label !== undefined && <p className="mb-1.5 font-semibold">{label}</p>}
      <Title
        id={id}
        dir="auto"
        className={`line-clamp-2 max-w-[1000px] pb-1 text-left font-bold leading-[1.12] tracking-[-0.02em] wrap-anywhere ${isPage ? 'text-[clamp(40px,4vw,58px)]' : 'text-[clamp(36px,3.6vw,52px)]'}`}
      >
        {title}
      </Title>
      {text !== '' && <p className="mt-2 text-balance text-[17px]">{text}</p>}
      {overview !== null && (
        <p dir="auto" className="mt-2 line-clamp-2 max-w-[640px] text-left text-pretty">
          {overview}
        </p>
      )}
      {children && (
        <div className="mt-[22px] flex flex-wrap items-center gap-3.5">{children}</div>
      )}
    </section>
  );
}
