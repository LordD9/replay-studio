import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { isValidElement, type ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it, vi } from "vitest";
import { json, renderApp, sharedPreferences, stubApi } from "../test/api";
import { WIN } from "../test/fixtures";
import { fr } from "./fr";

function speaks(languages: string[]) {
  vi.spyOn(Navigator.prototype, "languages", "get").mockReturnValue(languages);
}

describe("language", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("follows the browser at first launch", async () => {
    speaks(["fr-FR", "en-US"]);
    stubApi(() => json([WIN]));
    renderApp("/");

    expect(await screen.findByRole("heading", { name: "Parties" })).toBeVisible();
    expect(await screen.findByRole("columnheader", { name: "Carte" })).toBeVisible();
    expect(screen.getByText("Victoire")).toBeVisible();
    expect(document.documentElement.lang).toBe("fr");
  });

  it("falls back to English for a language it does not speak", async () => {
    speaks(["de-DE"]);
    stubApi(() => json([WIN]));
    renderApp("/");
    expect(await screen.findByRole("heading", { name: "Matches" })).toBeVisible();
  });

  it("switches from the header and remembers the choice", async () => {
    speaks(["en-US"]);
    stubApi(() => json([WIN]));
    const first = renderApp("/");
    await screen.findByText("Tarsis Ultra");

    await userEvent.click(screen.getByRole("button", { name: "taurine (account)" }));
    await userEvent.selectOptions(screen.getByLabelText("Language"), "fr");

    expect(screen.getByRole("heading", { name: "Parties" })).toBeVisible();
    expect(screen.getByText("Victoire")).toBeVisible();
    expect(localStorage.getItem("replay-studio-locale")).toBe("fr");
    expect(sharedPreferences).toEqual([
      '{"language":"en","minimap":null,"minimap_colours":null,"games":["dow4"]}',
      '{"language":"fr","minimap":null,"minimap_colours":null,"games":["dow4"]}',
    ]);

    first.unmount();
    renderApp("/");
    expect(await screen.findByRole("heading", { name: "Parties" })).toBeVisible();
    await userEvent.click(screen.getByRole("button", { name: "taurine (compte)" }));
    expect(screen.getByLabelText("Langue")).toHaveValue("fr");
  });

  it("keeps faction and map names as the game shows them", async () => {
    speaks(["fr"]);
    stubApi(() => json([WIN]));
    renderApp("/");
    expect(await screen.findByText("Tarsis Ultra")).toBeVisible();
    expect(screen.getAllByText("Space Marines")).not.toHaveLength(0);
    expect(screen.getAllByText("Necrons")).not.toHaveLength(0);
    expect(screen.getByText("Annihilation")).toBeVisible();
  });
});

/** Every string the French dictionary can produce, functions called with sample arguments. */
function frenchTexts(value: unknown, path: string): [string, string][] {
  if (typeof value === "string") {
    return [[path, value]];
  }
  if (typeof value === "function") {
    const produced: unknown = (value as (...args: unknown[]) => unknown)("X", "Y", "Z");
    if (isValidElement(produced)) {
      return [[path, renderToStaticMarkup(produced as ReactNode).replace(/<[^>]+>/g, "")]];
    }
    return frenchTexts(produced, path);
  }
  if (typeof value === "object" && value !== null) {
    return Object.entries(value).flatMap(([key, child]) => frenchTexts(child, `${path}.${key}`));
  }
  return [];
}

describe("French typography", () => {
  const texts = frenchTexts(fr, "fr");

  it("puts a non-breaking space before : ; ! and ?", () => {
    const wrong = texts.filter(([, text]) =>
      /(?:[^\u00a0\u202f]|^)[;!?]|[^\u00a0](?::(?![/\d]))/u.test(text),
    );
    expect(wrong).toEqual([]);
  });

  it("uses typographic apostrophes and « guillemets »", () => {
    const wrong = texts.filter(
      ([, text]) => /['"]/.test(text) || /«(?!\u00a0)|(?<!\u00a0)»/.test(text),
    );
    expect(wrong).toEqual([]);
  });
});
