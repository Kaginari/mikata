import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { Safe } from '../safe/Safe.tsx';
import { Icon } from './Icon.tsx';

/** A workspace page's head: its icon, the workspace, its title, one line about it, its actions. */
export function PageHead({
  icon,
  place,
  title,
  sub,
  children,
}: {
  icon: LucideIcon;
  /** The workspace, or the board's own part. */
  place: string;
  title: string;
  sub?: ReactNode;
  children?: ReactNode;
}) {
  return (
    <header className="pg-head">
      <span className="pg-icon" aria-hidden="true">
        <Icon icon={icon} />
      </span>
      <div>
        <h1>
          {title}{' '}
          <small>
            <Safe text={place} />
          </small>
        </h1>
        {sub && <p className="pg-sub">{sub}</p>}
      </div>
      {children}
    </header>
  );
}
