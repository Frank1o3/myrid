import "@myrid/ui/styles.css";
import { createRouter, Link, RouterView } from "@myrid/router";
import type { RouteLocation } from "@myrid/router";
import { AccessibleUiPage } from "./pages/accessible-ui";
import { HttpFormPage } from "./pages/http-form";
import { ProgressivePage } from "./pages/progressive";
import { RealtimePage } from "./pages/realtime";
import { SynchronousPage } from "./pages/synchronous";
import { TeamPage, WorkspaceLayout } from "./pages/team";

function NotFound(location: RouteLocation) {
  return <p role="status">No framework fixture for {location.path}</p>;
}

const router = createRouter(
  [
    { path: "/", component: SynchronousPage },
    { path: "/progressive", component: ProgressivePage },
    {
      path: "/workspace",
      layout: WorkspaceLayout,
      children: [
        {
          path: "teams/:teamId",
          loadData: async (location) => `team-data-${location.params.teamId}`,
          component: TeamPage,
        },
      ],
    },
    { path: "/http-form", component: HttpFormPage },
    { path: "/realtime", component: RealtimePage },
    { path: "/accessible-ui", component: AccessibleUiPage },
  ],
  // Keep in step with `[build].base` in myrid.toml.
  { notFound: NotFound, basePath: "/framework" },
);

export function App() {
  return (
    <main className="myrid-framework-example">
      <h1>Myrid frontend integration fixtures</h1>
      <nav aria-label="Framework fixtures">
        <Link router={router} to="/">Synchronous</Link>
        <Link router={router} to="/progressive">Progressive async</Link>
        <Link router={router} to="/workspace/teams/core">Nested route</Link>
        <Link router={router} to="/http-form">HTTP form</Link>
        <Link router={router} to="/realtime">Realtime</Link>
        <Link router={router} to="/accessible-ui">Accessible UI</Link>
      </nav>
      <RouterView id="framework-route-view" router={router} />
    </main>
  );
}
