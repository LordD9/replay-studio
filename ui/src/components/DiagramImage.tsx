import type { SvgDiagram } from "../api/generated/SvgDiagram";

export function DiagramImage({ diagram }: { diagram: SvgDiagram }) {
  const src = "data:image/svg+xml;utf8," + encodeURIComponent(diagram.svg);
  return <img className="diagram" src={src} alt={diagram.title} />;
}
