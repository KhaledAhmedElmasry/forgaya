import { Link } from 'react-router';

type BackLinkProps = {
  to: string;
  children: string;
};

/** Leads to the page above, right under the title of this one. */
export function BackLink(props: BackLinkProps) {
  return (
    <p className="-mt-4">
      <Link
        draggable={false}
        className="font-bold text-main hover:text-text"
        {...props}
      />
    </p>
  );
}
