import { fireEvent, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { json, renderApp, sharedPreferences, stubApi, storedPreferences } from "../test/api";
import { REVIEWED, recording } from "../test/fixtures";

async function openMatch(videoW = 1920, videoH = 1080) {
  vi.spyOn(HTMLMediaElement.prototype, "pause").mockReturnValue();
  stubApi(() => json({ ...REVIEWED, media: [recording("cc", { stage: "compressed" })] }));
  const view = renderApp("/matches/dow4/S1");
  await screen.findByRole("heading", { name: "Tarsis Ultra" });
  const video = view.container.querySelector("video");
  if (!video) {
    throw new Error("no video");
  }
  Object.defineProperty(video, "videoWidth", { value: videoW });
  Object.defineProperty(video, "videoHeight", { value: videoH });
  fireEvent.loadedMetadata(video);
  return { video, view };
}

async function calibrate() {
  const button = screen.getByRole("button", { name: "Calibrate the minimap" });
  await vi.waitFor(() => {
    expect(button).toBeEnabled();
  });
  await userEvent.click(button);
  return screen.getByRole("group", { name: "Minimap box" });
}

const place = (box: HTMLElement) => [
  box.style.left,
  box.style.top,
  box.style.width,
  box.style.height,
];

describe("minimap calibration", () => {
  it("pauses on the frame and starts at the default box of the video's own shape", async () => {
    const { video } = await openMatch(2560, 1080);
    const pause = vi.spyOn(video, "pause");

    const box = await calibrate();

    expect(pause).toHaveBeenCalledOnce();
    expect(place(box)).toEqual(["0%", "60%", "16.88%", "40%"]);
    expect(screen.getByRole("region", { name: "Minimap calibration" })).toHaveTextContent(
      "after changing the HUD Scale or the resolution",
    );
  });

  it("saves the box the player moved and resized, then starts from it next time", async () => {
    await openMatch();
    const box = await calibrate();

    await userEvent.type(box, "{ArrowRight}{ArrowRight}{ArrowUp}");
    await userEvent.type(box, "{Shift>}{ArrowRight}{ArrowDown}{/Shift}");
    expect(place(box)).toEqual(["2%", "59%", "23.5%", "41%"]);
    await userEvent.click(screen.getByRole("button", { name: "Save" }));

    const saved = { left: 2, top: 59, width: 23.5, height: 41 };
    expect(sharedPreferences.at(-1)).toBe(JSON.stringify({ language: "en", minimap: saved }));
    expect(storedPreferences.minimap).toEqual(saved);
    expect(screen.queryByRole("group", { name: "Minimap box" })).toBeNull();
    expect(await screen.findByText("Minimap saved")).toBeVisible();

    expect(place(await calibrate())).toEqual(["2%", "59%", "23.5%", "41%"]);
  });

  it("moves with the pointer and resizes from the corner, inside the frame", async () => {
    await openMatch();
    const box = await calibrate();
    const frame = box.parentElement;
    if (!frame) {
      throw new Error("no frame");
    }
    vi.spyOn(frame, "getBoundingClientRect").mockReturnValue(new DOMRect(0, 0, 1000, 500));

    fireEvent.pointerDown(box, { clientX: 100, clientY: 100 });
    fireEvent.pointerMove(window, { clientX: 200, clientY: 50 });
    fireEvent.pointerUp(window);
    expect(place(box)).toEqual(["10%", "50%", "22.5%", "40%"]);

    fireEvent.pointerMove(window, { clientX: 900, clientY: 50 });
    expect(place(box)).toEqual(["10%", "50%", "22.5%", "40%"]);

    const handle = within(box).getByTitle("Resize the minimap box");
    fireEvent.pointerDown(handle, { clientX: 300, clientY: 300 });
    fireEvent.pointerMove(window, { clientX: 400, clientY: 250 });
    fireEvent.pointerMove(window, { clientX: 9000, clientY: 250 });
    fireEvent.pointerUp(window);
    expect(place(box)).toEqual(["10%", "50%", "90%", "30%"]);
  });

  it("resets to the default crop, and cancel saves nothing", async () => {
    await openMatch();
    const box = await calibrate();
    await userEvent.type(box, "{ArrowLeft}{ArrowDown}");
    await userEvent.click(screen.getByRole("button", { name: "Save" }));
    await screen.findByText("Minimap saved");
    sharedPreferences.length = 0;

    await calibrate();
    await userEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(sharedPreferences).toEqual([]);

    await calibrate();
    await userEvent.click(screen.getByRole("button", { name: "Reset to default" }));
    expect(sharedPreferences).toEqual([JSON.stringify({ language: "en", minimap: null })]);
    expect(storedPreferences.minimap).toBeNull();
  });

  it("is kept when the player changes the language", async () => {
    await openMatch();
    const box = await calibrate();
    await userEvent.type(box, "{ArrowUp}");
    await userEvent.click(screen.getByRole("button", { name: "Save" }));
    await screen.findByText("Minimap saved");
    sharedPreferences.length = 0;

    await userEvent.click(screen.getByRole("button", { name: "taurine (account)" }));
    await userEvent.selectOptions(screen.getByLabelText("Language"), "fr");

    const french = {
      language: "fr",
      minimap: { left: 0, top: 59, width: 22.5, height: 40 },
    };
    await vi.waitFor(() => {
      expect(sharedPreferences).toEqual([JSON.stringify(french)]);
    });
    expect(storedPreferences).toEqual(french);
  });

  it("says why a save failed and keeps the box", async () => {
    await openMatch();
    const box = await calibrate();
    vi.stubGlobal(
      "fetch",
      vi.fn(() =>
        Promise.resolve(json({ error: "the minimap box must stay inside the frame" }, 422)),
      ),
    );

    await userEvent.type(box, "{ArrowUp}");
    await userEvent.click(screen.getByRole("button", { name: "Save" }));

    expect(await screen.findByRole("alert")).toBeVisible();
    expect(screen.getByRole("group", { name: "Minimap box" })).toBeVisible();
  });
});
