import type { RouteLocation } from "@myrid/router";

export function FeaturePage(location: RouteLocation) {
  return (
    <section>
      <h2>Lazy feature</h2>
      <p id="feature-id">Loaded route: {location.params.id}</p>
    </section>
  );
}
