import { Icon, type IconName } from './Icon';

type EmptyStateProps = {
  icon: IconName;
  title: string;
  text: string;
};

/** Says what a page will hold when there is nothing to show on it yet. */
export function EmptyState({ icon, title, text }: EmptyStateProps) {
  return (
    <div className="flex flex-1 flex-col items-center justify-center rounded-card bg-surface px-8 py-16 text-center">
      <span className="flex size-16 items-center justify-center rounded-panel bg-raised text-info">
        <Icon name={icon} size={30} />
      </span>
      <h2 className="mt-6 font-bold text-xl">{title}</h2>
      <p className="mt-2 max-w-md text-balance text-info">{text}</p>
    </div>
  );
}
