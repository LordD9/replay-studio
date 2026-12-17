import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { Timeline } from "./Timeline";

describe("Timeline", () => {
  it("places each fight on the match duration, coloured by importance", () => {
    render(
      <Timeline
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

  it("labels the axis every minute on a short match", () => {
    render(
      <Timeline
        durationS={180}
        markers={[{ start_s: 0, end_s: 10, kind: "fight", importance: "high", label: "Rush" }]}
      />,
    );
    expect(screen.getByText("03:00")).toBeInTheDocument();
    expect(screen.getByText("01:00")).toBeInTheDocument();
  });

  it("labels each row it shows", () => {
    render(
      <Timeline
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
    const { container } = render(<Timeline durationS={0} markers={[]} />);
    expect(container).toBeEmptyDOMElement();
  });
});
