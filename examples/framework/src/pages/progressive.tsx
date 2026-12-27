import { ResourceBoundary, resource } from "@myrid/runtime";
import { ErrorState, Skeleton } from "@myrid/ui";

export function ProgressivePage() {
  const summary = resource(
    () => "summary",
    () =>
      new Promise<string>((resolve) =>
        setTimeout(() => resolve("12 active projects"), 250),
      ),
  );
  const alerts = resource(
    () => "alerts",
    () =>
      new Promise<string>((resolve) =>
        setTimeout(() => resolve("3 unread alerts"), 600),
      ),
  );
  return (
    <section aria-labelledby="progressive-title">
      <h2 id="progressive-title">Independent loading regions</h2>
      <p>The page and both regions render before either request resolves.</p>
      <ResourceBoundary
        resource={summary}
        pending={<Skeleton width="12rem" height="1.5rem" />}
        render={(value) => <p id="summary-region">{value}</p>}
        error={(error, retry) => <ErrorState description={String(error)} onRetry={retry} />}
      />
      <ResourceBoundary
        resource={alerts}
        pending={<Skeleton width="9rem" height="1.5rem" />}
        render={(value) => <p id="alerts-region">{value}</p>}
        error={(error, retry) => <ErrorState description={String(error)} onRetry={retry} />}
      />
    </section>
  );
}
