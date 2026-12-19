import { describe, expect, it } from "vitest";
import { defaultMinimap, moveBox, resizeBox, savable } from "./minimap";

const BOX = { left: 10, top: 20, width: 30, height: 40 };

describe("defaultMinimap", () => {
  it("is a square of 0.4 frame heights at the bottom left, whatever the aspect ratio", () => {
    expect(defaultMinimap(1920, 1080)).toEqual({ left: 0, top: 60, width: 22.5, height: 40 });
    expect(defaultMinimap(2560, 1080)).toEqual({ left: 0, top: 60, width: 16.88, height: 40 });
  });

  it("assumes 16:9 until the video says its size", () => {
    expect(defaultMinimap(0, 0)).toEqual({ left: 0, top: 60, width: 22.5, height: 40 });
  });
});

describe("moveBox", () => {
  it("moves by a share of the frame and stays inside it", () => {
    expect(moveBox(BOX, 5, -10)).toEqual({ left: 15, top: 10, width: 30, height: 40 });
    expect(moveBox(BOX, -50, -50)).toEqual({ left: 0, top: 0, width: 30, height: 40 });
    expect(moveBox(BOX, 90, 90)).toEqual({ left: 70, top: 60, width: 30, height: 40 });
  });
});

describe("resizeBox", () => {
  it("moves the bottom right corner and keeps the top left corner", () => {
    expect(resizeBox(BOX, 5, -10)).toEqual({ left: 10, top: 20, width: 35, height: 30 });
  });

  it("stays inside the frame and keeps a visible size", () => {
    expect(resizeBox(BOX, 90, 90)).toEqual({ left: 10, top: 20, width: 90, height: 80 });
    expect(resizeBox(BOX, -90, -90)).toEqual({ left: 10, top: 20, width: 2, height: 2 });
  });
});

describe("savable", () => {
  it("rounds to hundredths of a percent", () => {
    expect(savable({ left: 1.234, top: 2.345, width: 3.456, height: 4.567 })).toEqual({
      left: 1.23,
      top: 2.35,
      width: 3.46,
      height: 4.57,
    });
  });

  it("never rounds past the frame, which the server refuses", () => {
    const saved = savable({ left: 83.125, top: 91.125, width: 16.875, height: 8.875 });
    expect(saved.left + saved.width).toBeLessThanOrEqual(100);
    expect(saved.top + saved.height).toBeLessThanOrEqual(100);
    expect(saved).toEqual({ left: 83.13, top: 91.13, width: 16.87, height: 8.87 });
  });
});
