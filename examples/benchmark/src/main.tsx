import { createRouter, Link, RouterView } from "@myrid/router";
import "./styles.css";

const query = new URLSearchParams(location.search);
const runId = query.get("run_id") ?? "missing-run-id";
const connectionSignals = {
  fast: { effectiveType: "4g", rtt: 40, downlink: 20, saveData: false },
  high_latency: { effectiveType: "4g", rtt: 800, downlink: 10, saveData: false },
  low_bandwidth: { effectiveType: "3g", rtt: 150, downlink: 0.5, saveData: false },
  save_data: { effectiveType: "4g", rtt: 40, downlink: 20, saveData: true },
};
const connectionMode = query.get("connection");
if (connectionMode === "unavailable") {
  Object.defineProperty(navigator, "connection", { configurable: true, value: undefined });
} else if (connectionMode && connectionMode in connectionSignals) {
  Object.defineProperty(navigator, "connection", {
    configurable: true,
    value: connectionSignals[connectionMode as keyof typeof connectionSignals],
  });
}

const routePaths = [
  "/route-01",
  "/route-02",
  "/route-03",
  "/route-04",
  "/route-05",
  "/route-06",
  "/route-07",
  "/route-08",
];

const router = createRouter([
  { path: "/", component: Home },
  { path: "/route-01", load: () => import("./routes/route-01").then((module) => module.Route01) },
  { path: "/route-02", load: () => import("./routes/route-02").then((module) => module.Route02) },
  { path: "/route-03", load: () => import("./routes/route-03").then((module) => module.Route03) },
  { path: "/route-04", load: () => import("./routes/route-04").then((module) => module.Route04) },
  { path: "/route-05", load: () => import("./routes/route-05").then((module) => module.Route05) },
  { path: "/route-06", load: () => import("./routes/route-06").then((module) => module.Route06) },
  { path: "/route-07", load: () => import("./routes/route-07").then((module) => module.Route07) },
  { path: "/route-08", load: () => import("./routes/route-08").then((module) => module.Route08) },
]);

function Home() {
  return (
    <section id="benchmark-home">
      <h2>Benchmark home</h2>
      <p>Eight route modules are available through the navigation links.</p>
    </section>
  );
}

async function nextPaint() {
  await new Promise<void>((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));
}

async function waitForNetworkIdle() {
  const startedAt = Date.now();
  let previousRequestCount = -1;
  let quietChecks = 0;
  while (Date.now() - startedAt < 15000) {
    const response = await fetch(
      "/__myrid-benchmark-requests?run_id=" + encodeURIComponent(runId),
      { cache: "no-store" },
    );
    if (!response.ok) throw new Error("request checkpoint failed");
    const checkpoint = await response.json();
    const activeRequests = checkpoint.requests.some(
      (request: { finishedAtMs: number | null }) => request.finishedAtMs === null,
    );
    if (!activeRequests && checkpoint.requests.length === previousRequestCount) {
      quietChecks += 1;
    } else {
      quietChecks = 0;
    }
    if (quietChecks >= 2) return checkpoint;
    previousRequestCount = checkpoint.requests.length;
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
  throw new Error("pre-navigation requests did not become idle");
}

function resourceDetails() {
  return performance
    .getEntriesByType("resource")
    .filter((entry) => !entry.name.includes("__myrid-benchmark-"))
    .map((entry) => {
      const resource = entry as PerformanceResourceTiming;
      return {
        url: new URL(resource.name).pathname,
        initiator: resource.initiatorType,
        transferSize: resource.transferSize,
        encodedBodySize: resource.encodedBodySize,
        decodedBodySize: resource.decodedBodySize,
        startTime: resource.startTime,
        duration: resource.duration,
        responseEnd: resource.responseEnd,
      };
    });
}

function resourceSnapshot() {
  const resources = resourceDetails();
  return {
    requestCount: resources.length,
    transferBytes: resources.reduce((total, resource) => total + resource.transferSize, 0),
    encodedBodyBytes: resources.reduce((total, resource) => total + resource.encodedBodySize, 0),
  };
}

async function runBenchmark() {
  try {
    await nextPaint();
    const initialRenderMs = performance.now();
    await new Promise((resolve) => setTimeout(resolve, 400));
    const checkpoint = await waitForNetworkIdle();
    const prefetchedRoutes = checkpoint.requests
      .map((request: { path: string }) => request.path)
      .filter((path: string) => /\/assets\/modules\/src\/routes\/route-\d{2}\.tsx\./.test(path));
    const mode = query.get("scenario") ?? "unknown";
    const connection = (navigator as Navigator & { connection?: unknown }).connection;
    const network = connection as {
      effectiveType?: string;
      rtt?: number;
      downlink?: number;
      saveData?: boolean;
    } | undefined;
    const adaptiveDefaultPreloads = navigator.onLine !== false
      && network !== undefined
      && network.saveData !== true
      && network.effectiveType !== "slow-2g"
      && network.effectiveType !== "2g"
      && (network.rtt ?? 0) <= 500
      && (network.downlink ?? 10) >= 1.5;
    const shouldPreload = mode === "eager"
      || mode === "adaptive-fast"
      || (mode === "adaptive-default" && adaptiveDefaultPreloads);
    if (shouldPreload && prefetchedRoutes.length < routePaths.length) {
      throw new Error(mode + " did not request all lazy routes before navigation");
    }
    if (!shouldPreload && prefetchedRoutes.length > 0) {
      throw new Error(mode + " fetched routes before navigation: " + prefetchedRoutes.join(", "));
    }
    if (mode === "adaptive-unavailable" && connection !== undefined) {
      throw new Error("unavailable connection scenario exposed navigator.connection");
    }

    const preNavigationResources = {
      ...resourceSnapshot(),
      resources: resourceDetails(),
    };
    const navigations = [];
    for (const path of routePaths) {
      const startedAt = performance.now();
      const succeeded = await router.navigate(path);
      await nextPaint();
      if (!succeeded || !document.querySelector("#benchmark-" + path.slice(1))) {
        throw new Error("route did not render: " + path);
      }
      navigations.push({
        path,
        durationMs: performance.now() - startedAt,
        cumulative: resourceSnapshot(),
      });
    }

    const navigation = performance.getEntriesByType("navigation")[0] as
      | PerformanceNavigationTiming
      | undefined;
    const result = {
      runId,
      scenario: mode,
      browser: navigator.userAgent,
      connection: connection ?? null,
      connectionMode,
      initialRenderMs,
      preNavigationCheckpointAtMs: checkpoint.checkpointAtMs,
      domContentLoadedMs: navigation?.domContentLoadedEventEnd ?? null,
      loadEventMs: navigation?.loadEventEnd ?? null,
      prefetchedRoutes,
      preNavigationResources,
      navigations,
      finalResources: {
        ...resourceSnapshot(),
        resources: resourceDetails(),
      },
    };
    const response = await fetch("/__myrid-benchmark-result", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(result),
    });
    if (!response.ok) throw new Error("benchmark result could not be delivered");
  } catch (error) {
    await fetch("/__myrid-benchmark-result", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ runId, error: String(error) }),
    });
  }
}

export function App() {
  return (
    <main>
      <h1>Myrid route delivery benchmark</h1>
      <nav aria-label="Benchmark routes">
        <Link router={router} to="/">Home</Link>
        <Link router={router} to="/route-01">Route 01</Link>
        <Link router={router} to="/route-02">Route 02</Link>
        <Link router={router} to="/route-03">Route 03</Link>
        <Link router={router} to="/route-04">Route 04</Link>
        <Link router={router} to="/route-05">Route 05</Link>
        <Link router={router} to="/route-06">Route 06</Link>
        <Link router={router} to="/route-07">Route 07</Link>
        <Link router={router} to="/route-08">Route 08</Link>
      </nav>
      <RouterView router={router} />
    </main>
  );
}

window.addEventListener("load", () => {
  void runBenchmark();
}, { once: true });
