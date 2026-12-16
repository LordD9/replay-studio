import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { SVG_WITH_SCRIPT } from "../test/fixtures";
import { DiagramImage } from "./DiagramImage";

describe("DiagramImage", () => {
  it("shows an untrusted svg as an image, never as inline markup", () => {
    const { container } = render(
      <DiagramImage diagram={{ title: "Plan", svg: SVG_WITH_SCRIPT }} />,
    );

    const img = container.querySelector("img");
    expect(img?.getAttribute("src")).toBe(
      "data:image/svg+xml;utf8," + encodeURIComponent(SVG_WITH_SCRIPT),
    );
    expect(img).toHaveAccessibleName("Plan");
    expect(container.querySelector("svg")).toBeNull();
    expect(container.querySelector("script")).toBeNull();
  });
});
