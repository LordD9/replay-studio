import type { Diagram } from "../api/generated/Diagram";

export function DiagramImage({ diagram }: { diagram: Diagram }) {
  const src = "data:image/svg+xml;utf8," + encodeURIComponent(diagram.svg);
  return <img className="diagram" src={src} alt={diagram.title} />;
}
