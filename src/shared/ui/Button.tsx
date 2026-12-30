import type { ComponentProps } from 'react';
import { Link, type LinkProps } from 'react-router';

/** `danger` is for what deletes something. */
type Look = 'main' | 'second' | 'danger';

/** A page that opens deletes nothing. */
type LinkLook = Exclude<Look, 'danger'>;

/** A place that wants all its buttons larger sets these two sizes around them. */
const SHAPE =
  'presses inline-flex min-h-(--button-height,42px) min-w-(--button-width,0) shrink-0 items-center justify-center whitespace-nowrap rounded-control px-6 font-bold disabled:cursor-default disabled:opacity-50 aria-disabled:cursor-default aria-disabled:opacity-70';

const LOOKS: Record<Look, string> = {
  main: 'bg-main text-deep enabled:not-aria-disabled:hover:bg-text',
  second: 'bg-raised text-text enabled:not-aria-disabled:hover:bg-line',
  danger: 'border border-danger text-text enabled:not-aria-disabled:hover:bg-raised',
};

const LINK_LOOKS: Record<LinkLook, string> = {
  main: 'bg-main text-deep hover:bg-text',
  second: 'bg-raised text-text hover:bg-line',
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
