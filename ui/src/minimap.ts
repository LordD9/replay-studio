import type { MinimapBox } from "./api/generated/MinimapBox";

/** The DoW4 minimap at the Medium HUD Scale is a square of this many screen heights, bottom left. */
const DEFAULT_HEIGHT = 40;
/** Frame height over width, until the video says its size. */
const UNKNOWN_ASPECT = 9 / 16;
/** Smallest side of a box, in percent of the frame. */
export const MIN_SIDE = 2;
/** What an arrow key moves or resizes by, in percent of the frame. */
export const KEY_STEP = 1;

const hundredths = (value: number) => Math.round(value * 100) / 100;

/** The built-in crop of `get_frames`: a square of 0.4 frame heights at the bottom left. */
export function defaultMinimap(videoW: number, videoH: number): MinimapBox {
  const aspect = videoW > 0 && videoH > 0 ? videoH / videoW : UNKNOWN_ASPECT;
  return {
    left: 0,
    top: 100 - DEFAULT_HEIGHT,
    width: hundredths(Math.min(100, DEFAULT_HEIGHT * aspect)),
    height: DEFAULT_HEIGHT,
  };
}

const clamp = (value: number, min: number, max: number) => Math.min(Math.max(value, min), max);

/** The box moved by `dx` and `dy` percent of the frame, kept inside it. */
export function moveBox(box: MinimapBox, dx: number, dy: number): MinimapBox {
  return {
    ...box,
    left: clamp(box.left + dx, 0, 100 - box.width),
    top: clamp(box.top + dy, 0, 100 - box.height),
  };
}

/** The box with its bottom right corner moved by `dx` and `dy` percent of the frame, kept inside it. */
export function resizeBox(box: MinimapBox, dx: number, dy: number): MinimapBox {
  return {
    ...box,
    width: clamp(box.width + dx, MIN_SIDE, 100 - box.left),
    height: clamp(box.height + dy, MIN_SIDE, 100 - box.top),
  };
}

/**
 * The box in hundredths of a percent, shrunk by a hundredth where rounding would push it past the
 * frame: the server refuses a box with `left + width` above 100.
 */
export function savable(box: MinimapBox): MinimapBox {
  const left = hundredths(box.left);
  const top = hundredths(box.top);
  let width = hundredths(box.width);
  let height = hundredths(box.height);
  while (left + width > 100) {
    width = hundredths(width - 0.01);
  }
  while (top + height > 100) {
    height = hundredths(height - 0.01);
  }
  return { left, top, width, height };
}

const HEX_CODE = /^#?([0-9a-f]{6})$/i;

/** A hex code as the game shows it, with or without `#` in any case, as the `#rrggbb` the server keeps. */
export function parseHexColour(text: string): string | null {
  const digits = HEX_CODE.exec(text.trim())?.[1];
  return digits === undefined ? null : `#${digits.toLowerCase()}`;
}
