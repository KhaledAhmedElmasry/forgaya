import {
  below,
  box,
  circle,
  corners,
  Drawing,
  everywhere,
  HEIGHT,
  outline,
  WIDTH,
} from './drawing';

/** Draws one poster. The number makes the posters of one set different. */
type Scene = (drawing: Drawing, part: number) => void;

const MIDDLE = WIDTH / 2;

/** The posters of titles that do not exist: simple places, in the app's colors. */
const SCENES: Record<string, Scene> = {
  lantern: (drawing, part) => {
    sky(drawing, 'deep', 'second');
    stars(drawing, part);
    moon(drawing, 50 + part * 48, 90, 26);
    hills(drawing, 'background', 330, 26, part);
    water(drawing, 360);
    for (let index = 0; index < part + 1; index += 1) {
      const side = index % 2 === 0 ? -1 : 1;
      const far = Math.ceil(index / 2);
      lantern(drawing, MIDDLE + side * far * 62, 400 - far * 46, 62 - far * 10);
    }
  },

  tide: (drawing, part) => {
    sky(drawing, 'blue', 'text');
    glow(drawing, 'text', 230 - part * 40, 170, 150);
    drawing.fill('text', circle(230 - part * 40, 170, 52));
    ['info', 'blue', 'second', 'raised', 'background'].forEach((color, index) => {
      const top = 230 + index * 58 - part * 14;
      const swing = 14 + part * 7;
      drawing.fill(
        color,
        below((x) => top + swing * Math.sin(x / (34 + index * 6) + index * 2 + part)),
      );
    });
  },

  kites: (drawing) => {
    sky(drawing, 'blue', 'main');
    const places = [
      [90, 110, 40],
      [235, 80, 26],
      [205, 215, 52],
      [70, 265, 22],
      [285, 300, 18],
      [135, 45, 14],
    ];
    places.forEach(([x = 0, y = 0, size = 0], index) => {
      kite(drawing, x, y, size, index % 2 === 0 ? 'text' : 'second');
    });
    hills(drawing, 'second', 420, 24, 2);
    hills(drawing, 'deep', 455, 18, 5);
  },

  lighthouse: (drawing) => {
    sky(drawing, 'raised', 'info');
    const lamp = 170;
    const beam = (x: number) => 0.55 * (1 - Math.abs(x - 220) / 330);
    drawing.fill('text', corners([220, lamp], [-90, 60], [-90, 200]), beam);
    drawing.fill('text', corners([220, lamp], [440, 100], [440, 210]), beam);
    drawing.fill('deep', corners([200, 195], [240, 195], [258, 430], [182, 430]));
    drawing.fill('text', corners([194, 265], [246, 265], [250, 310], [190, 310]), 0.8);
    drawing.fill('deep', box(220, 172, 34, 40, 6));
    drawing.fill('main', box(220, lamp, 20, 22, 4));
    drawing.fill('deep', corners([198, 154], [242, 154], [220, 130]));
    hills(drawing, 'background', 420, 22, 3);
    [250, 330, 385, 440, 480].forEach((y, index) => {
      drawing.fill('text', box(60 + index * 58, y, 300, 26, 13), 0.13);
    });
  },

  orchard: (drawing) => {
    sky(drawing, 'info', 'text');
    drawing.fill('main', circle(255, 110, 38), 0.8);
    hills(drawing, 'info', 290, 30, 1);
    hills(drawing, 'blue', 350, 24, 4);
    const trees = [
      [70, 330, 38],
      [175, 300, 50],
      [285, 345, 34],
      [120, 420, 56],
      [250, 435, 62],
    ];
    for (const [x = 0, y = 0, size = 0] of trees) {
      drawing.fill('deep', box(x, y + size, 7, size * 1.6, 3));
      drawing.fill('main', circle(x, y, size), 0.55);
      drawing.fill('text', outline(circle(x, y, size), 2), 0.9);
      drawing.fill('text', circle(x - size * 0.35, y - size * 0.35, size * 0.16), 0.8);
    }
    hills(drawing, 'raised', 480, 10, 2);
  },

  ferry: (drawing, part) => {
    const isMorning = part === 2;
    sky(drawing, isMorning ? 'second' : 'deep', isMorning ? 'info' : 'raised');
    if (isMorning) {
      glow(drawing, 'main', 250, 190, 200);
      drawing.fill('main', circle(250, 190, 46));
    } else {
      stars(drawing, 9);
      moon(drawing, 250, 100, 34);
    }
    boat(drawing, isMorning ? 150 : 190, 330);
    water(drawing, 350);
  },

  bakery: (drawing) => {
    sky(drawing, 'deep', 'second');
    stars(drawing, 4);
    moon(drawing, 80, 95, 30);
    drawing.fill('surface', box(55, 350, 150, 330));
    drawing.fill('raised', box(300, 380, 130, 330));
    glow(drawing, 'main', 180, 385, 170);
    drawing.fill('background', box(180, 390, 170, 260));
    drawing.fill('background', corners([80, 262], [280, 262], [180, 195]));
    drawing.fill('raised', box(245, 215, 20, 60));
    [230, 210, 235].forEach((x, index) => {
      drawing.fill('text', circle(x + 14, 165 - index * 34, 11 + index * 6), 0.22);
    });
    drawing.fill('main', box(180, 390, 126, 70, 8));
    drawing.fill('background', box(180, 390, 4, 70));
    drawing.fill('text', box(180, 300, 34, 34, 17), 0.85);
    drawing.fill('deep', box(MIDDLE, 485, WIDTH + 20, 60));
    for (let x = 105; x < 270; x += 30) {
      drawing.fill(x % 60 === 45 ? 'text' : 'info', box(x + 1, 344, 30, 26, 6));
    }
  },

  strings: (drawing, part) => {
    sky(drawing, part === 1 ? 'surface' : 'main', 'second');
    for (let index = 0; index < 12; index += 1) {
      const radius = 40 + index * 30;
      const x = part === 1 ? 0 : MIDDLE;
      const y = part === 1 ? HEIGHT : 256;
      drawing.fill(
        index % 3 === 0 ? 'main' : 'text',
        outline(circle(x, y, radius), 2 + (index % 4)),
        0.85 - index * 0.05,
      );
    }
    drawing.fill('deep', part === 1 ? circle(0, HEIGHT, 26) : circle(MIDDLE, 256, 26));
  },

  bridge: (drawing) => {
    sky(drawing, 'second', 'info');
    moon(drawing, 262, 100, 30);
    hills(drawing, 'blue', 280, 34, 6);
    drawing.fill('text', box(MIDDLE, 300, WIDTH + 20, 120), 0.92);
    drawing.fill('info', box(MIDDLE, 246, WIDTH + 20, 10));
    for (const x of [35, 171, 307]) {
      drawing.fill('second', box(x, 352, 100, 164, 50));
      drawing.fill('info', outline(box(x, 352, 100, 164, 50), 4));
    }
    water(drawing, 375);
  },

  letters: (drawing) => {
    sky(drawing, 'raised', 'info');
    const places = [
      [100, 120, 46],
      [230, 200, 62],
      [110, 310, 74],
      [255, 380, 40],
      [160, 455, 28],
    ];
    for (const [x = 0, y = 0, size = 0] of places) {
      const [half, tall] = [size, size * 0.62];
      drawing.fill('text', box(x, y, half * 2, tall * 2, 5));
      drawing.fill(
        'blue',
        outline(corners([x - half, y - tall], [x + half, y - tall], [x, y + 4]), 3),
      );
    }
  },

  aurora: (drawing, part) => {
    sky(drawing, 'deep', 'background');
    stars(drawing, part + 11);
    ['main', 'info', 'second'].forEach((color, index) => {
      const lineAt = (x: number) =>
        160 + index * 46 + 34 * Math.sin(x / (32 + part * 20) + index * 1.7 + part * 2);
      const above = (x: number, y: number) =>
        y > lineAt(x) ? 0 : 0.85 * (1 - (lineAt(x) - y) / 170);
      drawing.fill(color, everywhere, above);
    });
    drawing.fill('blue', corners([-60, 440], [90, 270], [220, 440]));
    drawing.fill('raised', corners([90, 450], [240, 235], [420, 450]));
    drawing.fill('text', corners([210, 278], [240, 235], [274, 278], [240, 264]), 0.9);
    hills(drawing, 'deep', 430, 14, 3);
  },

  clock: (drawing) => {
    sky(drawing, 'blue', 'deep');
    glow(drawing, 'info', MIDDLE, 230, 230);
    drawing.fill('deep', circle(MIDDLE, 230, 128));
    drawing.fill('text', outline(circle(MIDDLE, 230, 128), 7));
    for (let hour = 0; hour < 12; hour += 1) {
      const angle = (hour / 12) * 2 * Math.PI;
      const x = MIDDLE + Math.sin(angle) * 104;
      const y = 230 - Math.cos(angle) * 104;
      drawing.fill(
        hour % 3 === 0 ? 'main' : 'info',
        circle(x, y, hour % 3 === 0 ? 7 : 4),
      );
    }
    drawing.fill('text', corners([166, 236], [176, 236], [231, 158], [225, 153]));
    drawing.fill('main', corners([165, 225], [165, 236], [96, 205], [98, 199]));
    drawing.fill('text', circle(MIDDLE, 230, 9));
    [70, 171, 272].forEach((x, index) => {
      const size = index === 1 ? 46 : 60;
      drawing.fill('info', outline(circle(x, 440, size), 12), 0.8);
      drawing.fill('text', circle(x, 440, 10), 0.8);
    });
  },

  pool: (drawing) => {
    sky(drawing, 'info', 'second');
    for (let index = 0; index < 6; index += 1) {
      const ring = circle(MIDDLE, 280, 190 - index * 30);
      drawing.fill(index % 2 === 0 ? 'blue' : 'info', ring);
      drawing.fill('text', outline(ring, 2), 0.7);
    }
    star(drawing, MIDDLE, 280, 46);
    star(drawing, 62, 92, 26);
    star(drawing, 290, 452, 32);
  },
};

/** The file of a poster, from a name such as `/tide-2.png`. */
export function drawPoster(name: string): Buffer | null {
  const [, scene = '', part = ''] = /^\/([a-z]+)-(\d)\.png$/.exec(name) ?? [];
  const draw = SCENES[scene];
  if (draw === undefined) {
    return null;
  }

  const drawing = new Drawing();
  draw(drawing, Number(part));
  return drawing.toPng();
}

function sky(drawing: Drawing, top: string, bottom: string) {
  drawing.fill(top, everywhere);
  drawing.fill(bottom, everywhere, (_, y) => y / HEIGHT);
}

function glow(drawing: Drawing, color: string, x: number, y: number, radius: number) {
  const fromCenter = circle(x, y, 0);
  drawing.fill(color, circle(x, y, radius), (atX, atY) => {
    const left = 1 - fromCenter(atX, atY) / radius;
    return 0.5 * left * left;
  });
}

function moon(drawing: Drawing, x: number, y: number, radius: number) {
  glow(drawing, 'text', x, y, radius * 3.5);
  drawing.fill('text', circle(x, y, radius));
}

/** Always in the same places for the same number. */
function stars(drawing: Drawing, seed: number) {
  for (let index = 0; index < 34; index += 1) {
    const x = (index * 97 + seed * 53) % WIDTH;
    const y = (index * 61 + seed * 29) % 260;
    drawing.fill('text', circle(x, y, 0.6 + (index % 3) * 0.5), 0.7);
  }
}

function hills(
  drawing: Drawing,
  color: string,
  top: number,
  height: number,
  seed: number,
) {
  drawing.fill(
    color,
    below(
      (x) =>
        top +
        height * Math.sin(x / 61 + seed) +
        height * 0.5 * Math.sin(x / 27 + seed * 3),
    ),
  );
}

/** Dark water with short lines of light on it. */
function water(drawing: Drawing, top: number) {
  const surface = below(() => top);
  drawing.fill('surface', surface);
  drawing.fill('deep', surface, (_, y) => (y - top) / (HEIGHT - top));
  for (let index = 0; index < 16; index += 1) {
    const x = (index * 113 + top) % WIDTH;
    const y = top + 10 + index * 9;
    drawing.fill('info', box(x, y, 26 + (index % 4) * 14, 2.5, 1), 0.55);
  }
}

function lantern(drawing: Drawing, x: number, y: number, size: number) {
  glow(drawing, 'main', x, y, size * 2.2);
  drawing.fill('main', box(x, y, size, size * 1.25, size * 0.3));
  drawing.fill('text', box(x, y, size * 0.36, size * 1.02, size * 0.18), 0.75);
  for (const edge of [-1, 1]) {
    drawing.fill('deep', box(x, y + edge * size * 0.62, size * 0.62, size * 0.13, 2));
  }
}

function kite(drawing: Drawing, x: number, y: number, size: number, color: string) {
  const [left, right, top, bottom] = [x - size * 0.7, x + size * 0.7, y - size, y + size];
  drawing.fill(color, corners([x, top], [right, y], [x, bottom * 1.08], [left, y]));
  drawing.fill('deep', corners([x, top], [right, y], [x, y]), 0.25);
  drawing.fill('deep', corners([left, y], [x, y], [x, bottom * 1.08]), 0.25);
  for (let index = 1; index < 6; index += 1) {
    const swing = Math.sin(index * 1.4) * size * 0.22;
    drawing.fill(
      color,
      circle(x + swing, bottom * 1.08 + index * size * 0.24, size * 0.07),
    );
  }
}

function boat(drawing: Drawing, x: number, y: number) {
  drawing.fill(
    'deep',
    corners([x - 105, y], [x + 115, y], [x + 88, y + 44], [x - 82, y + 44]),
  );
  drawing.fill('text', box(x, y - 20, 150, 40, 5));
  drawing.fill('text', box(x + 8, y - 54, 92, 34, 5));
  drawing.fill('second', box(x - 14, y - 88, 24, 40, 3));
  for (let window = -2; window <= 2; window += 1) {
    drawing.fill('blue', box(x + window * 27, y - 20, 14, 14, 7));
  }
}

function star(drawing: Drawing, x: number, y: number, size: number) {
  const points = Array.from({ length: 10 }, (_, index): [number, number] => {
    const reach = index % 2 === 0 ? size : size * 0.45;
    const angle = (index / 10) * 2 * Math.PI;
    return [x + Math.sin(angle) * reach, y - Math.cos(angle) * reach];
  });
  drawing.fill('main', corners(...points));
}
