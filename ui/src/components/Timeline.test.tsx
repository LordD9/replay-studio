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
    render(<Timeline durationS={180} markers={[]} />);
    expect(screen.getByText("03:00")).toBeInTheDocument();
    expect(screen.getByText("01:00")).toBeInTheDocument();
  });

  it("copes with an empty match", () => {
    render(<Timeline durationS={0} markers={[]} />);
    expect(screen.getByRole("list", { name: "Fights" })).toBeEmptyDOMElement();
  });
});
