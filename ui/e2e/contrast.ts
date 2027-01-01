import type { Page } from "@playwright/test";

export type ContrastKind = "result" | "coaching" | "legend-text" | "legend-swatch";

export interface RenderedContrast {
  key: string;
  kind: ContrastKind;
  label: string;
  colour: string;
  backgroundColour: string;
  effectiveForeground: [number, number, number];
  effectiveBackground: [number, number, number];
  ratio: number;
}

type Rgb = [number, number, number];
interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

interface Target {
  element: Element;
  kind: ContrastKind;
  pseudo?: "::before";
}

/**
 * Read the painted background from a screenshot while reading foregrounds from computed styles.
 * This includes ancestor layers, gradients, alpha and pseudo-elements that token comparisons miss.
 */
export async function measureRenderedContrast(page: Page): Promise<RenderedContrast[]> {
  await page.evaluate(async () => {
    await document.fonts.ready;
  });
  const screenshot = await page.screenshot({ fullPage: true, animations: "disabled" });
  return page.evaluate(async (png): Promise<RenderedContrast[]> => {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    const canvas = document.createElement("canvas");
    canvas.width = image.naturalWidth;
    canvas.height = image.naturalHeight;
    const context = canvas.getContext("2d", { willReadFrequently: true });
    if (context === null) throw new Error("Cannot read the rendered screenshot");
    context.drawImage(image, 0, 0);

    const roundRgb = (rgb: Rgb): Rgb => [
      Math.round(rgb[0]),
      Math.round(rgb[1]),
      Math.round(rgb[2]),
    ];
    const scaleX = image.naturalWidth / window.innerWidth;
    const scaleY = image.naturalHeight / document.documentElement.scrollHeight;
    const pixel = (x: number, y: number): Rgb => {
      const left = Math.max(0, Math.min(canvas.width - 1, Math.floor(x)));
      const top = Math.max(0, Math.min(canvas.height - 1, Math.floor(y)));
      const data = context.getImageData(left, top, 1, 1).data;
      return [data[0] ?? 0, data[1] ?? 0, data[2] ?? 0];
    };
    const documentRect = (rect: Rect): Rect => ({
      x: (rect.x + window.scrollX) * scaleX,
      y: (rect.y + window.scrollY) * scaleY,
      width: rect.width * scaleX,
      height: rect.height * scaleY,
    });
    const dominantPixel = (rect: Rect): Rgb => {
      const box = documentRect(rect);
      const insetX = Math.min(2 * scaleX, box.width / 4);
      const insetY = Math.min(2 * scaleY, box.height / 4);
      const left = Math.max(0, Math.floor(box.x + insetX));
      const top = Math.max(0, Math.floor(box.y + insetY));
      const width = Math.max(1, Math.min(canvas.width - left, Math.ceil(box.width - 2 * insetX)));
      const height = Math.max(1, Math.min(canvas.height - top, Math.ceil(box.height - 2 * insetY)));
      const data = context.getImageData(left, top, width, height).data;
      const counts = new Map<number, { rgb: Rgb; count: number }>();
      for (let index = 0; index < data.length; index += 4) {
        const rgb: Rgb = [data[index] ?? 0, data[index + 1] ?? 0, data[index + 2] ?? 0];
        const key = (rgb[0] << 16) | (rgb[1] << 8) | rgb[2];
        const previous = counts.get(key);
        counts.set(key, { rgb, count: (previous?.count ?? 0) + 1 });
      }
      const dominant = [...counts.values()].sort((a, b) => b.count - a.count)[0];
      if (dominant === undefined) throw new Error("Cannot sample the rendered background");
      return dominant.rgb;
    };
    const parseColour = (value: string): { rgb: Rgb; alpha: number } => {
      const numbers = value.match(/[-+]?(?:\d+\.?\d*|\.\d+)(?:e[-+]?\d+)?/gi)?.map(Number) ?? [];
      if (!/^(?:rgba?|color)\(/.test(value) || numbers.length < 3) {
        throw new Error(`Unsupported computed colour: ${value}`);
      }
      const channels = value.startsWith("color(")
        ? numbers.slice(0, 3).map((channel) => channel * 255)
        : numbers.slice(0, 3);
      return {
        rgb: [channels[0] ?? 0, channels[1] ?? 0, channels[2] ?? 0],
        alpha: numbers.length > 3 ? (numbers[3] ?? 1) : 1,
      };
    };
    const composite = (foreground: Rgb, alpha: number, background: Rgb): Rgb => [
      foreground[0] * alpha + background[0] * (1 - alpha),
      foreground[1] * alpha + background[1] * (1 - alpha),
      foreground[2] * alpha + background[2] * (1 - alpha),
    ];
    const luminance = (rgb: Rgb): number => {
      const linear = rgb.map((channel) => {
        const value = channel / 255;
        return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
      });
      return 0.2126 * (linear[0] ?? 0) + 0.7152 * (linear[1] ?? 0) + 0.0722 * (linear[2] ?? 0);
    };
    const contrast = (first: Rgb, second: Rgb): number => {
      const a = luminance(first);
      const b = luminance(second);
      return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
    };
    const classKey = (element: Element, kind: ContrastKind): string => {
      const prefix = kind === "result" ? "result-" : kind === "coaching" ? "tone-" : "importance-";
      const name = [...element.classList].find((className) => className.startsWith(prefix));
      if (name === undefined) throw new Error(`Missing ${prefix} class on ${element.outerHTML}`);
      return `${kind}:${name}`;
    };
    const targets: Target[] = [
      ...[...document.querySelectorAll(".badge-result")].map((element): Target => ({
        element,
        kind: "result",
      })),
      ...[...document.querySelectorAll(".coaching .badge-tier")].map((element): Target => ({
        element,
        kind: "coaching",
      })),
      ...[...document.querySelectorAll(".legend li")].map((element): Target => ({
        element,
        kind: "legend-text",
      })),
      ...[...document.querySelectorAll(".legend li")].map((element): Target => ({
        element,
        kind: "legend-swatch",
        pseudo: "::before",
      })),
    ];

    return targets.map(({ element, kind, pseudo }) => {
      const style = getComputedStyle(element, pseudo ?? null);
      const rect = element.getBoundingClientRect();
      const backdropElement = pseudo === undefined ? element : (element.parentElement ?? element);
      const background = dominantPixel(backdropElement.getBoundingClientRect());
      let foreground: Rgb;
      if (pseudo === undefined) {
        const colour = parseColour(style.color);
        foreground = composite(colour.rgb, colour.alpha, background);
      } else {
        const width = Number.parseFloat(style.width);
        const height = Number.parseFloat(style.height);
        const swatch = {
          x: rect.x,
          y: rect.y + (rect.height - height) / 2,
          width,
          height,
        };
        const box = documentRect(swatch);
        foreground = pixel(box.x + box.width / 2, box.y + box.height / 2);
      }
      return {
        key: classKey(element, kind),
        kind,
        label: element.textContent.trim().replace(/\s+/g, " "),
        colour: pseudo === undefined ? style.color : style.backgroundColor,
        backgroundColour: style.backgroundColor,
        effectiveForeground: roundRgb(foreground),
        effectiveBackground: roundRgb(background),
        ratio: contrast(foreground, background),
      };
    });
  }, screenshot.toString("base64"));
}
