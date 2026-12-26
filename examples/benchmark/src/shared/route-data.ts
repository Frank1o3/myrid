import "./route-data.css";
import { formatRoute } from "./format";

const descriptions = [
  "Explore a catalog of local products.",
  "Review customer activity and saved items.",
  "Inspect reports shared across the application.",
  "Browse account settings and preferences.",
];

export function getRouteDescription(index: number) {
  return formatRoute(index) + " — " + descriptions[(index - 1) % descriptions.length];
}
