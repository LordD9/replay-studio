import { render, screen, within } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { MinimapColours } from "../api/generated/MinimapColours";
import { LocaleProvider } from "../i18n";
import { REVIEW_15, TACTICAL } from "../test/fixtures";
import { TacticalDiagramView } from "./TacticalDiagramView";

const COLOURS: MinimapColours = {
  you: "#00ff00",
  allies: ["#0000ff", "#00ffff"],
  enemies: ["#ff0000", "#ffff00", "#ff00ff"],
};

function show(colours: MinimapColours | null = null) {
  return render(
    <LocaleProvider>
      <TacticalDiagramView diagram={TACTICAL} colours={colours} />
    </LocaleProvider>,
  );
}

describe("TacticalDiagramView", () => {
  it("draws every group and arrow, with the zone and the labels", () => {
    const { container } = show();

    expect(container.querySelectorAll("circle.tactical-group")).toHaveLength(3);
    expect(
      [...container.querySelectorAll("circle.tactical-group")].map((c) =>
        c.getAttribute("data-side"),
      ),
    ).toEqual(["you", "ally", "enemy"]);
    expect(
      [...container.querySelectorAll("svg.tactical-map g.tactical-arrow")].map((a) =>
        a.getAttribute("data-kind"),
      ),
    ).toEqual(["retreat", "move", "attack"]);
    expect(container.querySelectorAll("rect.tactical-zone")).toHaveLength(1);
    const labels = [...container.querySelectorAll("svg.tactical-map .tactical-label")].map(
      (l) => l.textContent,
    );
    expect(labels).toEqual(["Enemy matrix", "Your army", "Ally", "Dreadnoughts"]);
    expect(screen.getByText("Fall back before the matrix fires.")).toBeVisible();
  });

  it("is an image named by a summary of the map", () => {
    show();

    expect(
      screen.getByRole("img", {
        name: "Retreat from the matrix. Map with 1 zone, 3 arrows. Groups: Your army (You), Ally (Ally), Dreadnoughts (Enemy).",
      }),
    ).toBeInTheDocument();
  });

  it("generates a legend of the sides and kinds of arrow it uses", () => {
    show();

    const legend = screen.getByRole("list", { name: "Legend" });
    expect(
      within(legend)
        .getAllByRole("listitem")
        .map((li) => li.textContent),
    ).toEqual(["You", "Ally", "Enemy", "Move", "Retreat", "Attack"]);
  });

  it("leaves out of the legend what the diagram does not draw", () => {
    render(
      <LocaleProvider>
        <TacticalDiagramView
          diagram={{
            ...TACTICAL,
            groups: TACTICAL.groups.filter((g) => g.side === "enemy"),
            arrows: TACTICAL.arrows.filter((a) => a.side === "enemy"),
          }}
          colours={null}
        />
      </LocaleProvider>,
    );

    const legend = screen.getByRole("list", { name: "Legend" });
    expect(
      within(legend)
        .getAllByRole("listitem")
        .map((li) => li.textContent),
    ).toEqual(["Enemy", "Attack"]);
  });

  it("takes the side colours from the player's minimap colours when set", () => {
    const { container } = show(COLOURS);

    const root = container.querySelector<HTMLElement>(".tactical-diagram");
    expect(root?.style.getPropertyValue("--side-you")).toBe("#00ff00");
    expect(root?.style.getPropertyValue("--side-ally")).toBe("#0000ff");
    expect(root?.style.getPropertyValue("--side-enemy")).toBe("#ff0000");
  });

  it("keeps the Studio's own palette when the player set no colours", () => {
    const { container } = show(null);

    expect(
      container.querySelector<HTMLElement>(".tactical-diagram")?.getAttribute("style"),
    ).toBeNull();
  });

  it("says the legend words in French", () => {
    localStorage.setItem("replay-studio-locale", "fr");
    show();

    const legend = screen.getByRole("list", { name: "Légende" });
    expect(
      within(legend)
        .getAllByRole("listitem")
        .map((li) => li.textContent),
    ).toEqual(["Toi", "Allié", "Ennemi", "Déplacement", "Repli", "Attaque"]);
  });

  it("draws each kind of arrow in the legend with the style it has on the map", () => {
    const { container } = show();

    const style = (root: ParentNode, kind: string) => {
      const line = root.querySelector(`g.tactical-arrow[data-kind="${kind}"] line`);
      return [
        line?.getAttribute("stroke-width"),
        line?.getAttribute("stroke-dasharray"),
        root.querySelectorAll(`g.tactical-arrow[data-kind="${kind}"] polygon`).length,
      ];
    };
    const legend = container.querySelector("ul.tactical-legend");
    expect(legend).not.toBeNull();
    expect(style(legend as ParentNode, "move")).toEqual(["1.5", null, 1]);
    expect(style(legend as ParentNode, "retreat")).toEqual(["2", "6 4", 1]);
    expect(style(legend as ParentNode, "attack")).toEqual(["4", null, 1]);
  });

  it("draws the three kinds on the map apart: thin, dashed, thick", () => {
    const { container } = show();

    const widths = [...container.querySelectorAll("svg.tactical-map g.tactical-arrow line")].map(
      (l) => [l.getAttribute("stroke-width") !== null, l.getAttribute("stroke-dasharray") !== null],
    );
    expect(widths).toEqual([
      [true, true],
      [true, false],
      [true, false],
    ]);
    const attack = container.querySelector(
      'svg.tactical-map g.tactical-arrow[data-kind="attack"] line',
    );
    const move = container.querySelector(
      'svg.tactical-map g.tactical-arrow[data-kind="move"] line',
    );
    expect(Number(attack?.getAttribute("stroke-width"))).toBeGreaterThan(
      2 * Number(move?.getAttribute("stroke-width")),
    );
  });

  it("frames a clustered diagram on its area and sizes text for the width it is drawn at", () => {
    const measured = vi
      .spyOn(Element.prototype, "getBoundingClientRect")
      .mockReturnValue({ width: 400 } as DOMRect);
    const { container } = render(
      <LocaleProvider>
        <TacticalDiagramView diagram={REVIEW_15} colours={null} />
      </LocaleProvider>,
    );
    measured.mockRestore();

    expect(container.querySelector("svg.tactical-map")?.getAttribute("viewBox")).toBe(
      "32.5 25.5 39 39",
    );
    const sizes = [...container.querySelectorAll("svg.tactical-map text")].map((t) =>
      Number(t.getAttribute("font-size")),
    );
    expect(sizes).toHaveLength(6);
    for (const size of sizes) {
      expect((size * 400) / 39).toBeCloseTo(12, 1);
    }
  });

  it("keeps every label box inside the framed viewBox", () => {
    const { container } = render(
      <LocaleProvider>
        <TacticalDiagramView diagram={REVIEW_15} colours={null} />
      </LocaleProvider>,
    );

    const boxes = [...container.querySelectorAll("[data-testid='label-box']")];
    expect(boxes).toHaveLength(6);
    for (const box of boxes) {
      const [x, y, w, h] = ["x", "y", "width", "height"].map((a) => Number(box.getAttribute(a)));
      expect(x).toBeGreaterThanOrEqual(32.5);
      expect(y).toBeGreaterThanOrEqual(25.5);
      expect((x ?? 0) + (w ?? 0)).toBeLessThanOrEqual(71.5);
      expect((y ?? 0) + (h ?? 0)).toBeLessThanOrEqual(64.5);
    }
  });

  it("shows where on the map the frame sits in a small inset", () => {
    render(
      <LocaleProvider>
        <TacticalDiagramView diagram={REVIEW_15} colours={null} />
      </LocaleProvider>,
    );

    const inset = screen.getByRole("img", { name: "Part of the map shown" });
    expect(inset.getAttribute("viewBox")).toBe("0 0 100 100");
    const framed = inset.querySelector("rect");
    expect(["x", "y", "width", "height"].map((a) => framed?.getAttribute(a))).toEqual([
      "32.5",
      "25.5",
      "39",
      "39",
    ]);
  });

  it("names the inset in French", () => {
    localStorage.setItem("replay-studio-locale", "fr");
    render(
      <LocaleProvider>
        <TacticalDiagramView diagram={REVIEW_15} colours={null} />
      </LocaleProvider>,
    );

    expect(screen.getByRole("img", { name: "Partie de la carte affichée" })).toBeInTheDocument();
  });

  it("shows no inset when the diagram uses the whole map", () => {
    show();

    expect(screen.queryByRole("img", { name: "Part of the map shown" })).toBeNull();
  });

  it("never writes markup from a label", () => {
    const { container } = render(
      <LocaleProvider>
        <TacticalDiagramView
          diagram={{
            ...TACTICAL,
            groups: [{ side: "you", label: "<b>x</b>", x: 30, y: 60, size: "small" }],
          }}
          colours={null}
        />
      </LocaleProvider>,
    );

    expect(container.querySelector("b")).toBeNull();
    expect(container).toHaveTextContent("<b>x</b>");
  });
});
