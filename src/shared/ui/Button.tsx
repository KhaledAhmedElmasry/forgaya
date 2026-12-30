import type { ComponentProps } from 'react';
import { Link, type LinkProps } from 'react-router';

/** `glass` is for a button on a picture, and `danger` for what deletes something. */
type Look = 'main' | 'second' | 'glass' | 'danger';

/** A page that opens deletes nothing. */
type LinkLook = Exclude<Look, 'danger'>;

/** A place that wants all its buttons larger sets these two sizes around them. */
const SHAPE =
  'presses inline-flex min-h-(--button-height,46px) min-w-(--button-width,0) shrink-0 items-center justify-center gap-2.5 whitespace-nowrap rounded-control px-6 font-bold disabled:cursor-default disabled:opacity-50 aria-disabled:cursor-default aria-disabled:opacity-70';

const LOOKS: Record<Look, string> = {
  main: 'shines text-deep enabled:not-aria-disabled:hover:brightness-110',
  second: 'raised text-text enabled:not-aria-disabled:hover:brightness-125',
  glass: 'glass text-text enabled:not-aria-disabled:hover:brightness-125',
  danger:
    'raised border border-danger text-text enabled:not-aria-disabled:hover:brightness-125',
};

const LINK_LOOKS: Record<LinkLook, string> = {
  main: 'shines text-deep hover:brightness-110',
  second: 'raised text-text hover:brightness-125',
  glass: 'glass text-text hover:brightness-125',
};

type ButtonProps = Omit<ComponentProps<'button'>, 'className'> & {
  look?: Look;
};

/**
 * With `aria-disabled` in place of `disabled` the keyboard can stay on it. It is less
 * pale then, because it still has something to say.
 */
export function Button({ look = 'main', ...props }: ButtonProps) {
  return <button type="button" {...props} className={`${SHAPE} ${LOOKS[look]}`} />;
}

type ButtonLinkProps = Omit<LinkProps, 'className'> & {
  look?: LinkLook;
};

/** Looks like a button, and opens a page. */
export function ButtonLink({ look = 'main', ...props }: ButtonLinkProps) {
  return <Link draggable={false} className={`${SHAPE} ${LINK_LOOKS[look]}`} {...props} />;
}
