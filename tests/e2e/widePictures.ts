import { below, box, circle, corners, Drawing, everywhere, outline } from './drawing';

/** Draws one wide picture, for a picture that is `wide` and 100 high. */
type Scene = (draw: Fill, wide: number, sky: string, dark: string) => void;
type Fill = Drawing['fill'];

/** Plain shapes, as in the approved design. */
const SCENES: Record<string, Scene> = {
  mountains: (fill, wide, sky, dark) => {
    fill('text', circle(wide * 0.7, 32, 18), 0.25);
    const top = (x: number) => 44 + 26 * Math.abs(((x / 34) % 2) - 1) + 9 * Math.sin(x);
    fill(dark, corners([-20, 120], [wide * 0.28, 36], [wide * 0.62, 120]));
    fill(dark, corners([wide * 0.4, 120], [wide * 0.72, 50], [wide * 1.15, 120]), 0.8);
    fill(sky, below(top), 0.12);
  },

  columns: (fill, wide, sky, dark) => {
    [0.12, 0.3, 0.47, 0.66, 0.84].forEach((at, index) => {
      const isDark = index % 2 === 1;
      const height = 150 - index * 14;
      fill(isDark ? dark : 'text', box(wide * at, 100, 16, height), isDark ? 1 : 0.22);
    });
    fill(sky, box(wide / 2, 100, wide, 12), 0.6);
  },

  waves: (fill, _wide, sky, dark) => {
    const wave = (top: number, long: number) =>
      below((x: number) => top + 11 * Math.sin(x / long + top));
    fill(dark, wave(46, 21), 0.9);
    fill('text', wave(70, 26), 0.16);
    fill(sky, wave(88, 17), 0.7);
  },

  rings: (fill, wide, _sky, dark) => {
    const middle = wide * 0.6;
    fill('text', outline(circle(middle, 50, 44), 6), 0.25);
    fill('text', outline(circle(middle, 50, 66), 2), 0.18);
    fill(dark, circle(middle, 50, 23));
  },
};

/** The colors of the sky and of what stands before it. */
const COLORS = [
  ['second', 'background'],
  ['blue', 'surface'],
  ['muted', 'line'],
  ['line', 'background'],
  ['info', 'line'],
] as const;

/** The file of a wide picture, from a name such as `/waves-3.png`, in this size. */
export function drawWidePicture(name: string, width: number, height: number) {
  const [, scene = '', number = ''] = /^\/([a-z]+)-(\d+)\.png$/.exec(name) ?? [];
  const draw = SCENES[scene];
  if (draw === undefined) {
    return null;
  }

  const [sky, dark] = COLORS[Number(number) % COLORS.length] ?? COLORS[0];
  const drawing = new Drawing(width, height);
  const size = height / 100;
  // The scenes are 100 high, so what they say about a point is made larger here.
  const fill: Fill = (color, shape, opacity) =>
    drawing.fill(
      color,
      (x, y) => shape(x / size, y / size) * size,
      typeof opacity === 'function' ? (x, y) => opacity(x / size, y / size) : opacity,
    );
  drawing.fill(sky, everywhere);
  draw(fill, width / size, sky, dark);
  return drawing.toPng();
}
