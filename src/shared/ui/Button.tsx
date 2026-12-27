import type { ComponentProps } from 'react';
import { Link, type LinkProps } from 'react-router';

type Look = 'main' | 'second';

/** A place that wants all its buttons larger sets these two sizes around them. */
const SHAPE =
  'inline-flex min-h-(--button-height,42px) min-w-(--button-width,0) shrink-0 items-center justify-center rounded-control px-6 font-bold disabled:cursor-default disabled:opacity-50';

const LOOKS: Record<Look, string> = {
  main: 'bg-main text-deep enabled:hover:bg-text',
  second: 'bg-raised text-text enabled:hover:bg-line',
};

const LINK_LOOKS: Record<Look, string> = {
  main: 'bg-main text-deep hover:bg-text',
  second: 'bg-raised text-text hover:bg-line',
};

type ButtonProps = Omit<ComponentProps<'button'>, 'className'> & {
  look?: Look;
};

export function Button({ look = 'main', ...props }: ButtonProps) {
  return <button type="button" {...props} className={`${SHAPE} ${LOOKS[look]}`} />;
}

type ButtonLinkProps = Omit<LinkProps, 'className'> & {
  look?: Look;
};

/** Looks like a button, and opens a page. */
export function ButtonLink({ look = 'main', ...props }: ButtonLinkProps) {
  return <Link draggable={false} className={`${SHAPE} ${LINK_LOOKS[look]}`} {...props} />;
}
