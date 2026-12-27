import { useParams, useSearchParams } from 'react-router';
import type { TitleKey, TitleKind } from '@/shared/bridge/library';

/** The title that the address of the page names. */
export function useTitleKey(kind: TitleKind): TitleKey {
  const { name = '' } = useParams();
  const [search] = useSearchParams();
  const year = search.get('year');

  return { kind, name, year: year === null ? null : Number(year) };
}
