"""Run repeatable delivery benchmarks in Firefox against a locally throttled server."""

from __future__ import annotations

import argparse
import csv
import json
import math
import os
import platform
import shutil
import statistics
import subprocess
import tempfile
import threading
import time
from datetime import datetime, timezone
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse


ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / "examples" / "benchmark"
DEFAULT_OUTPUT = ROOT / "benchmarks" / "results" / "milestone-9-firefox.json"
ROUTE_PATTERN = "/assets/modules/src/routes/route-"


class BenchmarkState:
    def __init__(self) -> None:
        self.lock = threading.Lock()
        self.transfer_lock = threading.Lock()
        self.finished = threading.Event()
        self.dist: Path | None = None
        self.latency_ms = 0
        self.bytes_per_second = 1
        self.next_transfer_at = 0.0
        self.requests: list[dict[str, object]] = []
        self.result: dict[str, object] | None = None

    def reset(self, dist: Path, latency_ms: int, bytes_per_second: int) -> None:
        with self.lock:
            self.dist = dist
            self.latency_ms = latency_ms
            self.bytes_per_second = bytes_per_second
            self.requests = []
            self.result = None
            self.finished.clear()
        with self.transfer_lock:
            self.next_transfer_at = time.monotonic()

    def begin(self, path: str) -> dict[str, object]:
        record: dict[str, object] = {
            "path": urlparse(path).path,
            "startedAtMs": time.monotonic() * 1000,
            "status": None,
            "bodyBytes": 0,
            "finishedAtMs": None,
        }
        with self.lock:
            self.requests.append(record)
        return record

    def snapshot(self) -> list[dict[str, object]]:
        with self.lock:
            return [dict(record) for record in self.requests]

    def set_result(self, result: dict[str, object]) -> None:
        with self.lock:
            self.result = result
            self.finished.set()

    def reserve_transfer(self, byte_count: int) -> float:
        with self.transfer_lock:
            now = time.monotonic()
            finish = max(now, self.next_transfer_at) + byte_count / self.bytes_per_second
            wait = finish - now
            self.next_transfer_at = finish
        return wait


STATE = BenchmarkState()


class BenchmarkHandler(SimpleHTTPRequestHandler):
    def translate_path(self, path: str) -> str:
        request_path = urlparse(path).path
        dist = STATE.dist
        if dist is not None:
            if request_path in ("", "/", "/index.html"):
                return str(dist / "index.html")
            if request_path == "/manifest.json":
                return str(dist / "manifest.json")
            if request_path.startswith("/assets/"):
                assets = (dist / "assets").resolve()
                resolved = (assets / request_path.removeprefix("/assets/")).resolve()
                if resolved == assets or assets in resolved.parents:
                    return str(resolved)
                return str(assets / "__invalid_asset_path__")
        return super().translate_path(path)

    def do_GET(self) -> None:
        request_path = urlparse(self.path).path
        if request_path == "/__myrid-benchmark-requests":
            self.send_json({
                "requests": self.STATE_snapshot_without_control(),
                "checkpointAtMs": time.monotonic() * 1000,
            })
            return
        if request_path == "/favicon.ico":
            self.request_record = STATE.begin(self.path)
            time.sleep(STATE.latency_ms / 1000)
            self.send_response(204)
            self.send_header("Content-Length", "0")
            self.end_headers()
            self.finish_request_record()
            return
        self.request_record = STATE.begin(self.path)
        time.sleep(STATE.latency_ms / 1000)
        super().do_GET()
        self.finish_request_record()

    def do_POST(self) -> None:
        if urlparse(self.path).path != "/__myrid-benchmark-result":
            self.send_error(404)
            return
        length = int(self.headers.get("Content-Length", "0"))
        try:
            result = json.loads(self.rfile.read(length))
        except (json.JSONDecodeError, UnicodeDecodeError) as error:
            self.send_error(400, str(error))
            return
        if isinstance(result, dict):
            STATE.set_result(result)
        self.send_response(204)
        self.end_headers()

    def send_response(self, code: int, message: str | None = None) -> None:
        record = getattr(self, "request_record", None)
        if record is not None:
            record["status"] = code
        super().send_response(code, message)

    def send_json(self, value: object) -> None:
        body = json.dumps(value).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def copyfile(self, source, outputfile) -> None:
        sent = 0
        try:
            while chunk := source.read(16 * 1024):
                time.sleep(STATE.reserve_transfer(len(chunk)))
                outputfile.write(chunk)
                sent += len(chunk)
        finally:
            record = getattr(self, "request_record", None)
            if record is not None:
                record["bodyBytes"] = sent

    def finish_request_record(self) -> None:
        record = getattr(self, "request_record", None)
        if record is not None:
            record["finishedAtMs"] = time.monotonic() * 1000

    def STATE_snapshot_without_control(self) -> list[dict[str, object]]:
        return [
            record
            for record in STATE.snapshot()
            if not str(record["path"]).startswith("/__myrid-benchmark-")
        ]

    def log_message(self, _format: str, *_args: object) -> None:
        pass


def build_projects(temporary_root: Path) -> dict[str, Path]:
    projects: dict[str, Path] = {}
    for mode in ("eager", "progressive", "adaptive"):
        project = temporary_root / mode
        project.mkdir()
        shutil.copytree(FIXTURE / "src", project / "src")
        (project / "myrid.toml").write_text(
            'entry = "src/main.tsx"\noutput = "dist"\n\n'
            f'[build]\ndelivery = "{mode}"\nbase = "/"\n',
            encoding="utf-8",
        )
        build = subprocess.run(
            ["cargo", "run", "-q", "-p", "myrid-cli", "--", "build", str(project)],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        if build.returncode:
            raise RuntimeError(f"{mode} fixture build failed:\n{build.stderr}")
        projects[mode] = project / "dist"
    return projects


def firefox_executable() -> str:
    firefox = shutil.which("firefox") or shutil.which("firefox-esr")
    if firefox is None:
        raise RuntimeError("Firefox is not installed.")
    return firefox


def run_browser(
    firefox: str,
    base_url: str,
    scenario: str,
    connection: str | None,
    run_id: str,
) -> dict[str, object]:
    with tempfile.TemporaryDirectory(prefix="myrid-benchmark-firefox-") as profile:
        query = f"scenario={scenario}&run_id={run_id}"
        if connection:
            query += f"&connection={connection}"
        process = subprocess.Popen(
            [firefox, "--headless", "--no-remote", "--profile", profile, f"{base_url}/?{query}"],
            cwd=ROOT,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        try:
            if not STATE.finished.wait(120):
                raise TimeoutError(f"Firefox benchmark timed out: {scenario}, {run_id}")
            if process.poll() is not None:
                raise RuntimeError(f"Firefox exited before reporting: {scenario}, {run_id}")
            result = STATE.result
            if result is None:
                raise RuntimeError(f"Firefox sent no benchmark result: {scenario}, {run_id}")
            if result.get("runId") != run_id:
                raise RuntimeError(f"Firefox returned the wrong run ID: {result.get('runId')}")
            if result.get("error"):
                raise RuntimeError(f"Browser benchmark failed: {result['error']}")
            return result
        finally:
            process.terminate()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)


def percentile95(values: list[float]) -> float:
    ordered = sorted(values)
    return ordered[max(0, math.ceil(len(ordered) * 0.95) - 1)]


def summarize(runs: list[dict[str, object]]) -> list[dict[str, object]]:
    groups: dict[tuple[str, str], list[dict[str, object]]] = {}
    for run in runs:
        key = (str(run["network"]["name"]), str(run["scenario"]))
        groups.setdefault(key, []).append(run)

    summaries = []
    for (network, scenario), group in groups.items():
        browser_results = [run["browserResult"] for run in group]
        initial = [float(result["initialRenderMs"]) for result in browser_results]
        route_times = [
            float(navigation["durationMs"])
            for result in browser_results
            for navigation in result["navigations"]
        ]
        initial_bytes = [
            float(result["preNavigationResources"]["transferBytes"]) for result in browser_results
        ]
        cumulative_bytes = [
            float(result["finalResources"]["transferBytes"]) for result in browser_results
        ]
        server_bytes = [float(run["serverBodyBytes"]) for run in group]
        initial_resources = [
            result["preNavigationResources"]["resources"] for result in browser_results
        ]
        initial_javascript_bytes = [
            sum(
                int(resource["transferSize"])
                for resource in resources
                if str(resource["url"]).endswith((".js", ".mjs"))
            )
            for resources in initial_resources
        ]
        initial_css_bytes = [
            sum(
                int(resource["transferSize"])
                for resource in resources
                if str(resource["url"]).endswith(".css")
            )
            for resources in initial_resources
        ]
        duplicate_timing_entries = [
            len(resources) - len({str(resource["url"]) for resource in resources})
            for resources in (result["finalResources"]["resources"] for result in browser_results)
        ]
        duplicate_server_requests = []
        for run in group:
            request_paths = [
                str(request["path"])
                for request in run["serverRequests"]
                if not str(request["path"]).startswith("/__myrid-benchmark-")
            ]
            duplicate_server_requests.append(len(request_paths) - len(set(request_paths)))
        summaries.append({
            "network": network,
            "scenario": scenario,
            "runs": len(group),
            "initialRenderMedianMs": statistics.median(initial),
            "routeNavigationMedianMs": statistics.median(route_times),
            "routeNavigationP95Ms": percentile95(route_times),
            "initialResourceRequestMedian": statistics.median(
                int(result["preNavigationResources"]["requestCount"])
                for result in browser_results
            ),
            "initialJavaScriptTransferMedianBytes": statistics.median(initial_javascript_bytes),
            "initialCssTransferMedianBytes": statistics.median(initial_css_bytes),
            "initialResourceTransferMedianBytes": statistics.median(initial_bytes),
            "cumulativeResourceTransferMedianBytes": statistics.median(cumulative_bytes),
            "serverBodyBytesMedian": statistics.median(server_bytes),
            "duplicateResourceTimingEntriesMedian": statistics.median(duplicate_timing_entries),
            "duplicateServerRequestsMedian": statistics.median(duplicate_server_requests),
            "medianPreNavigationRouteRequests": statistics.median([
                len(result["prefetchedRoutes"]) for result in browser_results
            ]),
        })
    return summaries


def compact_run(run: dict[str, object]) -> dict[str, object]:
    browser_result = run["browserResult"]
    return {
        "runId": run["runId"],
        "scenario": run["scenario"],
        "network": run["network"]["name"],
        "repetition": run["repetition"],
        "connectionInfo": browser_result["connection"],
        "connectionMode": browser_result["connectionMode"],
        "initialRenderMs": browser_result["initialRenderMs"],
        "domContentLoadedMs": browser_result["domContentLoadedMs"],
        "loadEventMs": browser_result["loadEventMs"],
        "preNavigationRouteCount": len(browser_result["prefetchedRoutes"]),
        "preNavigationRequestCount": run["preNavigationRequestCount"],
        "preNavigationResourceRequestCount": browser_result["preNavigationResources"]["requestCount"],
        "preNavigationTransferBytes": browser_result["preNavigationResources"]["transferBytes"],
        "preNavigationJavaScriptTransferBytes": sum(
            int(resource["transferSize"])
            for resource in browser_result["preNavigationResources"]["resources"]
            if str(resource["url"]).endswith((".js", ".mjs"))
        ),
        "preNavigationCssTransferBytes": sum(
            int(resource["transferSize"])
            for resource in browser_result["preNavigationResources"]["resources"]
            if str(resource["url"]).endswith(".css")
        ),
        "finalTransferBytes": browser_result["finalResources"]["transferBytes"],
        "finalEncodedBodyBytes": browser_result["finalResources"]["encodedBodyBytes"],
        "serverRequestCount": len(run["serverRequests"]),
        "serverBodyBytes": run["serverBodyBytes"],
        "duplicateServerRequests": run["duplicateServerRequests"],
        "navigationCount": len(browser_result["navigations"]),
    }


def write_run_log(path: Path, runs: list[dict[str, object]]) -> int:
    rows = [compact_run(run) for run in runs]
    fields = list(rows[0]) if rows else []
    with path.open("w", newline="", encoding="utf-8") as output:
        writer = csv.DictWriter(output, fieldnames=fields)
        writer.writeheader()
        for row in rows:
            writer.writerow({
                **row,
                "connectionInfo": json.dumps(row["connectionInfo"], separators=(",", ":")),
            })
    return len(rows)


def write_resource_log(path: Path, runs: list[dict[str, object]]) -> int:
    fields = [
        "runId",
        "network",
        "scenario",
        "repetition",
        "path",
        "status",
        "serverBodyBytes",
        "serverStartedAtMs",
        "serverFinishedAtMs",
        "preNavigation",
        "initiator",
        "transferSize",
        "encodedBodySize",
        "decodedBodySize",
        "resourceStartTimeMs",
        "resourceDurationMs",
        "resourceResponseEndMs",
    ]
    count = 0
    with path.open("w", newline="", encoding="utf-8") as output:
        writer = csv.DictWriter(output, fieldnames=fields)
        writer.writeheader()
        for run in runs:
            browser_result = run["browserResult"]
            checkpoint_at = float(browser_result["preNavigationCheckpointAtMs"])
            timings: dict[str, list[dict[str, object]]] = {}
            for resource in browser_result["finalResources"]["resources"]:
                timings.setdefault(str(resource["url"]), []).append(resource)
            for request in run["serverRequests"]:
                path_name = str(request["path"])
                matches = timings.get(path_name, [])
                timing = matches.pop(0) if matches else {}
                writer.writerow({
                    "runId": run["runId"],
                    "network": run["network"]["name"],
                    "scenario": run["scenario"],
                    "repetition": run["repetition"],
                    "path": path_name,
                    "status": request["status"],
                    "serverBodyBytes": request["bodyBytes"],
                    "serverStartedAtMs": round(float(request["startedAtMs"]), 3),
                    "serverFinishedAtMs": round(float(request["finishedAtMs"]), 3),
                    "preNavigation": float(request["startedAtMs"]) <= checkpoint_at,
                    "initiator": timing.get("initiator", ""),
                    "transferSize": timing.get("transferSize", ""),
                    "encodedBodySize": timing.get("encodedBodySize", ""),
                    "decodedBodySize": timing.get("decodedBodySize", ""),
                    "resourceStartTimeMs": round(float(timing["startTime"]), 3) if timing else "",
                    "resourceDurationMs": round(float(timing["duration"]), 3) if timing else "",
                    "resourceResponseEndMs": round(float(timing["responseEnd"]), 3) if timing else "",
                })
                count += 1
    return count


def write_navigation_log(path: Path, runs: list[dict[str, object]]) -> int:
    fields = [
        "runId",
        "network",
        "scenario",
        "repetition",
        "route",
        "durationMs",
        "newRequestCount",
        "newTransferBytes",
        "newEncodedBodyBytes",
        "cumulativeRequestCount",
        "cumulativeTransferBytes",
        "cumulativeEncodedBodyBytes",
    ]
    count = 0
    with path.open("w", newline="", encoding="utf-8") as output:
        writer = csv.DictWriter(output, fieldnames=fields)
        writer.writeheader()
        for run in runs:
            previous = run["browserResult"]["preNavigationResources"]
            for navigation in run["browserResult"]["navigations"]:
                cumulative = navigation["cumulative"]
                writer.writerow({
                    "runId": run["runId"],
                    "network": run["network"]["name"],
                    "scenario": run["scenario"],
                    "repetition": run["repetition"],
                    "route": navigation["path"],
                    "durationMs": round(float(navigation["durationMs"]), 2),
                    "newRequestCount": int(cumulative["requestCount"]) - int(previous["requestCount"]),
                    "newTransferBytes": int(cumulative["transferBytes"]) - int(previous["transferBytes"]),
                    "newEncodedBodyBytes": int(cumulative["encodedBodyBytes"]) - int(previous["encodedBodyBytes"]),
                    "cumulativeRequestCount": cumulative["requestCount"],
                    "cumulativeTransferBytes": cumulative["transferBytes"],
                    "cumulativeEncodedBodyBytes": cumulative["encodedBodyBytes"],
                })
                previous = cumulative
                count += 1
    return count


def environment(firefox: str) -> dict[str, object]:
    version = subprocess.run(
        [firefox, "--version"],
        capture_output=True,
        text=True,
        check=False,
    ).stdout.strip()
    cpu = platform.processor()
    cpuinfo = Path("/proc/cpuinfo")
    if not cpu and cpuinfo.is_file():
        cpu = next(
            (
                line.split(":", 1)[1].strip()
                for line in cpuinfo.read_text(errors="replace").splitlines()
                if line.lower().startswith(("model name", "hardware"))
            ),
            "",
        )
    memory_bytes = None
    meminfo = Path("/proc/meminfo")
    if meminfo.is_file():
        memory_line = next(
            (line for line in meminfo.read_text().splitlines() if line.startswith("MemTotal:")),
            None,
        )
        if memory_line:
            memory_bytes = int(memory_line.split()[1]) * 1024
    commit = subprocess.run(
        ["git", "rev-parse", "--short", "HEAD"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    ).stdout.strip()
    dirty = bool(subprocess.run(
        ["git", "status", "--short"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    ).stdout.strip())
    compiler = subprocess.run(
        ["rustc", "--version"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    ).stdout.strip()
    return {
        "firefox": version,
        "platform": platform.platform(),
        "processor": cpu or "not reported",
        "memoryBytes": memory_bytes,
        "logicalCpus": os.cpu_count(),
        "python": platform.python_version(),
        "rustc": compiler,
        "repositoryCommit": commit,
        "workingTreeDirty": dirty,
    }


def parse_args(arguments: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repeat", type=int, default=3, help="fresh Firefox runs per scenario/profile")
    parser.add_argument(
        "--network",
        choices=("all", "fast", "high-latency", "low-bandwidth"),
        default="all",
        help="select a controlled local-server profile",
    )
    parser.add_argument("--output", type=Path, default=DEFAULT_OUTPUT)
    return parser.parse_args(arguments)


def main(arguments: list[str] | None = None) -> int:
    args = parse_args(arguments)
    if args.repeat < 1:
        raise SystemExit("--repeat must be at least 1")
    firefox = firefox_executable()
    profiles = [
        {"name": "fast", "latency_ms": 10, "bytes_per_second": 8 * 1024 * 1024},
        {"name": "high-latency", "latency_ms": 250, "bytes_per_second": 8 * 1024 * 1024},
        {"name": "low-bandwidth", "latency_ms": 10, "bytes_per_second": 128 * 1024},
    ]
    if args.network != "all":
        profiles = [profile for profile in profiles if profile["name"] == args.network]

    server = ThreadingHTTPServer(("127.0.0.1", 0), partial(BenchmarkHandler, directory=ROOT))
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    base_url = f"http://127.0.0.1:{server.server_port}"
    runs: list[dict[str, object]] = []
    try:
        with tempfile.TemporaryDirectory(prefix="myrid-benchmark-builds-") as temporary:
            builds = build_projects(Path(temporary))
            cases = [
                ("eager", "eager", None),
                ("progressive", "progressive", None),
                ("adaptive", "adaptive-default", None),
                ("adaptive", "adaptive-fast", "fast"),
                ("adaptive", "adaptive-high-latency", "high_latency"),
                ("adaptive", "adaptive-low-bandwidth", "low_bandwidth"),
                ("adaptive", "adaptive-save-data", "save_data"),
                ("adaptive", "adaptive-unavailable", "unavailable"),
            ]
            for profile in profiles:
                for mode, scenario, connection in cases:
                    for repetition in range(1, args.repeat + 1):
                        run_id = f"{profile['name']}-{scenario}-{repetition}-{time.time_ns()}"
                        STATE.reset(builds[mode], profile["latency_ms"], profile["bytes_per_second"])
                        browser_result = run_browser(
                            firefox, base_url, scenario, connection, run_id
                        )
                        requests = STATE.snapshot()
                        checkpoint_at = float(
                            browser_result["preNavigationCheckpointAtMs"]
                        )
                        pre_navigation = [
                            item for item in requests
                            if float(item["startedAtMs"]) <= checkpoint_at
                        ]
                        runs.append({
                            "runId": run_id,
                            "scenario": scenario,
                            "network": profile,
                            "repetition": repetition,
                            "browserResult": browser_result,
                            "serverRequests": requests,
                            "preNavigationRequestCount": len(pre_navigation),
                            "serverBodyBytes": sum(int(item["bodyBytes"]) for item in requests),
                            "duplicateServerRequests": max(
                                0,
                                len([
                                    item for item in requests
                                    if not str(item["path"]).startswith("/__myrid-benchmark-")
                                ])
                                - len({
                                    str(item["path"])
                                    for item in requests
                                    if not str(item["path"]).startswith("/__myrid-benchmark-")
                                }),
                            ),
                        })
                        print(
                            f"{profile['name']} {scenario} run {repetition}/{args.repeat}: "
                            f"initial={browser_result['initialRenderMs']:.1f}ms "
                            f"pre-navigation-transfer={browser_result['preNavigationResources']['transferBytes']}B "
                            f"final-transfer={browser_result['finalResources']['transferBytes']}B "
                            f"requests={len(requests)}"
                        )
    finally:
        server.shutdown()
        server.server_close()

    resource_log = args.output.with_name(args.output.stem + ".resources.csv")
    resource_count = write_resource_log(resource_log, runs)
    navigation_log = args.output.with_name(args.output.stem + ".navigations.csv")
    navigation_count = write_navigation_log(navigation_log, runs)
    run_log = args.output.with_name(args.output.stem + ".runs.csv")
    run_count = write_run_log(run_log, runs)
    report = {
        "capturedAt": datetime.now(timezone.utc).isoformat(),
        "environment": environment(firefox),
        "fixture": "examples/benchmark (8 lazy routes and shared JS/CSS dependencies)",
        "methodology": {
            "freshFirefoxProfilePerRun": True,
            "server": "local threaded HTTP/1.0 static server with independent fixed per-request latency and shared response-byte rate profiles",
            "measurements": [
                "initial render after two animation frames",
                "each router navigation through route commit and two animation frames",
                "Resource Timing request count, transferSize, encodedBodySize, JavaScript/CSS transfer bytes, per-resource start/duration, and cumulative totals after each navigation",
                "server request paths, status codes, response body bytes, and request timestamps",
            ],
            "browserSignals": {
                "fast": "test-only navigator.connection stub: 4g, 40ms RTT, 20Mbps downlink, saveData false",
                "high_latency": "test-only navigator.connection stub: 4g, 800ms RTT, 10Mbps downlink, saveData false",
                "low_bandwidth": "test-only navigator.connection stub: 3g, 150ms RTT, 0.5Mbps downlink, saveData false",
                "save_data": "test-only navigator.connection stub: 4g, 40ms RTT, 20Mbps downlink, saveData true",
                "unavailable": "navigator.connection explicitly unavailable",
                "adaptive-default": "Firefox navigator.connection left unchanged; records actual browser capability",
            },
            "scenarioCount": len(cases),
            "totalRuns": len(runs),
        },
        "repetitionsPerCase": args.repeat,
        "networkProfiles": profiles,
        "summary": summarize(runs),
        "resourceLog": resource_log.name,
        "resourceLogRecords": resource_count,
        "navigationLog": navigation_log.name,
        "navigationLogRecords": navigation_count,
        "runLog": run_log.name,
        "runLogRecords": run_count,
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"Saved benchmark report to {args.output}")
    print(f"Saved per-request measurements to {resource_log}")
    print(f"Saved per-navigation measurements to {navigation_log}")
    print(f"Saved per-run measurements to {run_log}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
