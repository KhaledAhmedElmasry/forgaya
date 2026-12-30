import { readFileSync } from 'node:fs';
import { crc32, deflateSync } from 'node:zlib';

/** The size that the posters are drawn in. The real ones are wider. */
export const WIDTH = 342;
export const HEIGHT = 513;

type Color = [red: number, green: number, blue: number];

/** The colors of Forgaya by their name, such as `main`. No other is ever used. */
const PALETTE = new Map(
  [
    ...readFileSync('src/styles/tokens.css', 'utf8').matchAll(
      /--color-(\w+):\s*#([0-9a-f]{6})/g,
    ),
  ].map(([, name = '', hex = '']) => [name, colorOf(hex)]),
);

function colorOf(hex: string): Color {
  const [red = 0, green = 0, blue = 0] = Buffer.from(hex, 'hex');
  return [red, green, blue];
}

/** How far a point is from the edge of a shape, in pixels. Inside is below zero. */
export type Shape = (x: number, y: number) => number;

/** One number for a whole shape, or another one for each point. */
type Opacity = number | Shape;

/** A picture that is made by laying shapes over each other. It is a poster by itself. */
export class Drawing {
  readonly #pixels: Float32Array;

  constructor(
    readonly width = WIDTH,
    readonly height = HEIGHT,
  ) {
    this.#pixels = new Float32Array(width * height * 3);
  }

  fill(name: string, shape: Shape, opacity: Opacity = 1) {
    const color = PALETTE.get(name);
    if (color === undefined) {
      throw new Error(`${name} is not in the palette`);
    }
    for (let y = 0; y < this.height; y += 1) {
      for (let x = 0; x < this.width; x += 1) {
        // Half covered at the edge itself, so edges are smooth.
        const covered = clamp(0.5 - shape(x, y));
        if (covered > 0) {
          const strength = typeof opacity === 'number' ? opacity : clamp(opacity(x, y));
          this.#mix(x, y, color, covered * strength);
        }
      }
    }
  }

  #mix(x: number, y: number, color: Color, strength: number) {
    const start = (y * this.width + x) * 3;
    for (let index = 0; index < 3; index += 1) {
      const old = this.#pixels[start + index] ?? 0;
      this.#pixels[start + index] = old + ((color[index] ?? 0) - old) * strength;
    }
  }

  /** The bytes of a PNG file. */
  toPng(): Buffer {
    const rowSize = this.width * 3;
    // Every row starts with a zero, which says that it is stored as it is.
    const rows = Buffer.alloc((rowSize + 1) * this.height);
    for (let y = 0; y < this.height; y += 1) {
      const row = this.#pixels.subarray(y * rowSize, (y + 1) * rowSize);
      rows.set(row.map(Math.round), y * (rowSize + 1) + 1);
    }

    const header = Buffer.alloc(13);
    header.writeUInt32BE(this.width, 0);
    header.writeUInt32BE(this.height, 4);
    // 8 bits for each of red, green and blue.
    header.set([8, 2], 8);

    return Buffer.concat([
      Buffer.from('\x89PNG\r\n\x1a\n', 'latin1'),
      pngPart('IHDR', header),
      pngPart('IDAT', deflateSync(rows)),
      pngPart('IEND', Buffer.alloc(0)),
    ]);
  }
}

function pngPart(name: string, data: Buffer) {
  const size = Buffer.alloc(4);
  size.writeUInt32BE(data.length);
  const body = Buffer.concat([Buffer.from(name, 'latin1'), data]);
  const check = Buffer.alloc(4);
  check.writeUInt32BE(crc32(body));
  return Buffer.concat([size, body, check]);
}

export const clamp = (value: number) => Math.min(Math.max(value, 0), 1);

export const everywhere: Shape = () => -1;

export const circle =
  (centerX: number, centerY: number, radius: number): Shape =>
  (x, y) =>
    Math.hypot(x - centerX, y - centerY) - radius;

/** Only the edge of another shape, as a line. */
export const outline =
  (shape: Shape, thickness: number): Shape =>
  (x, y) =>
    Math.abs(shape(x, y)) - thickness / 2;

/** Around its center, so it is easy to place things in the middle. */
export const box =
  (centerX: number, centerY: number, width: number, height: number, corner = 0): Shape =>
  (x, y) => {
    const besideX = Math.abs(x - centerX) - width / 2 + corner;
    const besideY = Math.abs(y - centerY) - height / 2 + corner;
    const outside = Math.hypot(Math.max(besideX, 0), Math.max(besideY, 0));
    return outside + Math.min(Math.max(besideX, besideY), 0) - corner;
  };

/** Everything under a line that goes up and down, such as hills or waves. */
export const below =
  (heightAt: (x: number) => number): Shape =>
  (x, y) =>
    heightAt(x) - y;

/** A shape with straight sides, from its corners. */
export const corners =
  (...points: [x: number, y: number][]): Shape =>
  (x, y) => {
    let nearest = Number.POSITIVE_INFINITY;
    let isInside = false;
    points.forEach(([toX, toY], index) => {
      const [fromX, fromY] = points.at(index - 1) ?? [toX, toY];
      const [sideX, sideY] = [toX - fromX, toY - fromY];
      const along = clamp(
        ((x - fromX) * sideX + (y - fromY) * sideY) / (sideX ** 2 + sideY ** 2),
      );
      nearest = Math.min(
        nearest,
        Math.hypot(x - fromX - sideX * along, y - fromY - sideY * along),
      );
      if (fromY > y !== toY > y && x < fromX + (sideX * (y - fromY)) / sideY) {
        isInside = !isInside;
      }
    });
    return isInside ? -nearest : nearest;
  };
