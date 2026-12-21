import { render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { MinimapColours } from "../api/generated/MinimapColours";
import { LocaleProvider } from "../i18n";
import { TACTICAL } from "../test/fixtures";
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
    ).toEqual(["Vous", "Allié", "Ennemi", "Déplacement", "Repli", "Attaque"]);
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
