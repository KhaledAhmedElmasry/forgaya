import type { ReactNode } from 'react';
import { Icon } from './Icon';

type NoticeProps = {
  /** What went wrong, or what the viewer has to know before it does. */
  kind: 'problem' | 'warning';
  /** `alert` when it comes after something that the viewer did. */
  role?: 'alert' | 'status';
  isSmall?: boolean;
  children: ReactNode;
};

const COLORS = { problem: 'text-danger', warning: 'text-warning' };

/** A message with a small mark in its color. The words keep the color of all text. */
export function Notice({ kind, role, isSmall = false, children }: NoticeProps) {
  return (
    <p role={role} className={`flex items-start gap-3 ${isSmall ? 'text-sm' : ''}`}>
      <span className={`shrink-0 ${COLORS[kind]} ${isSmall ? 'mt-px' : 'mt-0.5'}`}>
        <Icon name={kind} size={isSmall ? 18 : 20} />
      </span>
      <span className="min-w-0 wrap-anywhere">{children}</span>
    </p>
  );
}
