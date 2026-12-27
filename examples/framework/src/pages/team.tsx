import type { RouteLayoutProps, RouteLocation } from "@myrid/router";

export function WorkspaceLayout(props: RouteLayoutProps) {
  return (
    <section data-workspace-layout="">
      <h2>Workspace</h2>
      {props.children}
    </section>
  );
}

export function TeamPage(location: RouteLocation) {
  return (
    <article>
      <h3>Team {location.params.teamId}</h3>
      <p>Loaded record: {String(location.data?.["/workspace/teams/:teamId"] ?? "pending")}</p>
    </article>
  );
}
