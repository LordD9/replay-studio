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
    expect(sharedPreferences.at(-1)).toBe(
      JSON.stringify({ language: "en", minimap: saved, minimap_colours: null }),
    );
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
    expect(sharedPreferences).toEqual([
      JSON.stringify({ language: "en", minimap: null, minimap_colours: null }),
    ]);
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
      minimap_colours: null,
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

  describe("team colours", () => {
    const colourBox = (side: string) => screen.getByRole("textbox", { name: side });
    const swatch = (side: string) =>
      screen.getByLabelText<HTMLInputElement>(`${side}: pick a colour`);
    const enter = async (side: string, text: string) => {
      await userEvent.clear(colourBox(side));
      await userEvent.type(colourBox(side), text);
    };

    it("saves what the player types as lowercase #rrggbb, next to the box", async () => {
      await openMatch();
      await calibrate();

      await enter("You", "FF2FD6");
      await enter("Allies", "#00Ff00");
      await enter("Enemies", " 0000ff ");
      expect(swatch("You").value).toBe("#ff2fd6");
      await userEvent.click(screen.getByRole("button", { name: "Save" }));

      const colours = { you: "#ff2fd6", allies: "#00ff00", enemies: "#0000ff" };
      const box = { left: 0, top: 60, width: 22.5, height: 40 };
      expect(sharedPreferences.at(-1)).toBe(
        JSON.stringify({ language: "en", minimap: box, minimap_colours: colours }),
      );
      expect(storedPreferences.minimap_colours).toEqual(colours);

      await calibrate();
      expect(colourBox("You")).toHaveValue("#ff2fd6");
      expect(swatch("Enemies").value).toBe("#0000ff");
    });

    it("keeps the swatch and the code in sync", async () => {
      await openMatch();
      await calibrate();

      fireEvent.change(swatch("Allies"), { target: { value: "#123abc" } });
      expect(colourBox("Allies")).toHaveValue("#123abc");

      await enter("Allies", "ABCDEF");
      expect(swatch("Allies").value).toBe("#abcdef");
    });

    it("refuses an invalid code, says so and disables Save until it is fixed", async () => {
      await openMatch();
      await calibrate();
      const save = screen.getByRole("button", { name: "Save" });
      expect(save).toBeEnabled();

      await enter("You", "red");
      await enter("Allies", "#12345");
      await enter("Enemies", "GGGGGG");
      expect(save).toBeDisabled();
      expect(screen.getAllByText(/six digits from 0 to 9 and A to F/)).toHaveLength(3);
      expect(colourBox("You")).toBeInvalid();

      await enter("You", "ff0000");
      await enter("Allies", "00ff00");
      expect(save).toBeDisabled();
      await enter("Enemies", "0000ff");
      expect(save).toBeEnabled();
    });

    it("needs the three colours or none", async () => {
      await openMatch();
      await calibrate();

      await enter("You", "ff0000");
      expect(screen.getByRole("button", { name: "Save" })).toBeDisabled();
      expect(screen.getAllByText("Fill in the three colours, or empty them all.")).toHaveLength(2);

      await userEvent.clear(colourBox("You"));
      expect(screen.getByRole("button", { name: "Save" })).toBeEnabled();
    });

    it("clears the colours and keeps the saved box", async () => {
      await openMatch();
      await calibrate();
      expect(screen.getByRole("button", { name: "Clear colours" })).toBeDisabled();
      await enter("You", "ff0000");
      await enter("Allies", "00ff00");
      await enter("Enemies", "0000ff");
      await userEvent.click(screen.getByRole("button", { name: "Save" }));
      await screen.findByText("Minimap saved");

      const box = await calibrate();
      await userEvent.type(box, "{ArrowUp}");
      await userEvent.click(screen.getByRole("button", { name: "Clear colours" }));

      expect(sharedPreferences.at(-1)).toBe(
        JSON.stringify({
          language: "en",
          minimap: { left: 0, top: 60, width: 22.5, height: 40 },
          minimap_colours: null,
        }),
      );
      expect(storedPreferences.minimap_colours).toBeNull();
      expect(await screen.findByText("Team colours cleared")).toBeVisible();
    });

    it("is kept when the player changes the language", async () => {
      await openMatch();
      await calibrate();
      await enter("You", "ff0000");
      await enter("Allies", "00ff00");
      await enter("Enemies", "0000ff");
      await userEvent.click(screen.getByRole("button", { name: "Save" }));
      await screen.findByText("Minimap saved");
      sharedPreferences.length = 0;

      await userEvent.click(screen.getByRole("button", { name: "taurine (account)" }));
      await userEvent.selectOptions(screen.getByLabelText("Language"), "fr");

      await vi.waitFor(() => {
        expect(sharedPreferences).toHaveLength(1);
      });
      expect(storedPreferences).toMatchObject({
        language: "fr",
        minimap_colours: { you: "#ff0000", allies: "#00ff00", enemies: "#0000ff" },
      });
    });
  });
});
