import { render } from '@testing-library/react';
import { expect, test } from 'vitest';
import '@/shared/text';
import { Logo } from '@/shared/ui/Logo';

// Two logos on one page with the same mask id would share one mask, and the second
// would lose its holes as soon as the first leaves the page.
test('every logo on a page cuts its own holes', () => {
  const { container } = render(
    <>
      <Logo />
      <Logo />
    </>,
  );

  const masks = [...container.querySelectorAll('mask')].map((mask) => mask.id);
  const used = [...container.querySelectorAll('[mask]')].map((part) =>
    part.getAttribute('mask'),
  );

  expect(new Set(masks).size).toBe(2);
  expect(used).toEqual(masks.map((id) => `url(#${id})`));
});
