import { render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { Timeline } from "./Timeline";

describe("Timeline", () => {
  it("places each fight on the match duration, coloured by importance", () => {
    render(
      <Timeline
        game="dow4"
        durationS={600}
        markers={[
          {
            start_s: 60,
            end_s: 120,
            kind: "fight",
            importance: "low",
            label: "Skirmish at the relic",
          },
        ]}
      />,
    );

    const fight = screen.getByText(/Skirmish at the relic,/).closest("li");
    expect(fight).toHaveStyle({ left: "10%", width: "10%" });
    expect(fight).toHaveAttribute("data-importance", "low");
    expect(fight).toHaveTextContent("01:00 to 02:00, low importance");
  });

  it("lines a tooltip up with the edge of the track its fight is near", () => {
    const fight = (start_s: number, label: string) => ({
      start_s,
      end_s: start_s + 10,
      kind: "fight" as const,
      importance: "high" as const,
      label,
    });
    render(
      <Timeline
        game="lol"
        durationS={1800}
        markers={[fight(60, "First blood"), fight(900, "Dragon"), fight(1435, "Baron")]}
      />,
    );
    const host = (label: string) =>
      screen.getByRole("tooltip", { name: new RegExp(label) }).parentElement;
    expect(host("First blood")).toHaveClass("tooltip-align-start");
    expect(host("Dragon")).toHaveClass("tooltip-align-center");
    expect(host("Baron")).toHaveClass("tooltip-align-end");
  });

  it("labels the axis every minute on a short match", () => {
    render(
      <Timeline
        game="dow4"
        durationS={180}
        markers={[{ start_s: 0, end_s: 10, kind: "fight", importance: "high", label: "Rush" }]}
      />,
    );
    expect(screen.getByText("03:00")).toBeInTheDocument();
    expect(screen.getByText("01:00")).toBeInTheDocument();
  });

  it("labels a 42 minute key every ten minutes, so the labels fit a phone", () => {
    render(
      <Timeline
        game="wow"
        durationS={2551}
        markers={[{ start_s: 0, end_s: 10, kind: "fight", importance: "high", label: "Boss" }]}
      />,
    );
    expect(screen.getByText("40:00")).toBeInTheDocument();
    expect(screen.queryByText("05:00")).toBeNull();
  });

  it("puts the bosses and the findings of a key on their own rows", () => {
    render(
      <Timeline
        game="wow"
        durationS={600}
        markers={[
          {
            start_s: 0,
            end_s: 10,
            kind: "fight",
            importance: "high",
            label: "encounter 1, killed",
          },
          { start_s: 20, end_s: 21, kind: "finding", importance: "low", label: "idle" },
        ]}
      />,
    );
    expect(
      within(screen.getByRole("list", { name: "Bosses" })).getByText("encounter 1, killed"),
    ).toBeInTheDocument();
    expect(
      within(screen.getByRole("list", { name: "Findings" })).getByText("idle"),
    ).toBeInTheDocument();
  });

  it("labels each row it shows", () => {
    render(
      <Timeline
        game="dow4"
        durationS={600}
        markers={[{ start_s: 0, end_s: 10, kind: "fight", importance: "high", label: "Rush" }]}
        chapters={[
          { start_s: 0, end_s: 60, tone: "good", title: "Opening", note: "", annotations: [] },
        ]}
      />,
    );
    expect(screen.getByText("Chapters")).toBeInTheDocument();
    expect(screen.getByText("Fights")).toBeInTheDocument();
    expect(screen.getByText("Major fight")).toBeInTheDocument();
  });

  it("shows nothing for a match without fights or chapters", () => {
    const { container } = render(<Timeline game="dow4" durationS={0} markers={[]} />);
    expect(container).toBeEmptyDOMElement();
  });
});
