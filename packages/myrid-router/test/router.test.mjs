import test from "node:test";
import assert from "node:assert/strict";

import { matchRoute } from "../src/index.js";

const component = () => {
  throw new Error("matching tests must not render route components");
};

test("matches the root and normalizes trailing slashes", () => {
  const routes = [
    { path: "/", component },
    { path: "/settings", component },
  ];
  assert.equal(matchRoute(routes, "https://myrid.test/").path, "/");
  assert.equal(
    matchRoute(routes, "https://myrid.test/settings/").path,
    "/settings",
  );
  assert.equal(
    matchRoute(routes, "https://myrid.test/settings/").status,
    "matched",
  );
});

test("static paths win over dynamic paths", () => {
  const routes = [
    { path: "/users/:id", component },
    { path: "/users/new", component },
  ];
  const match = matchRoute(routes, "https://myrid.test/users/new");
  assert.equal(match.pattern, "/users/new");
  assert.equal(Object.keys(match.params).length, 0);
});

test("matches lazy routes without invoking their module loader", () => {
  let loads = 0;
  const match = matchRoute(
    [
      {
        path: "/dashboard",
        load: async () => {
          loads += 1;
          return component;
        },
      },
    ],
    "https://myrid.test/dashboard",
  );
  assert.equal(match.status, "matched");
  assert.equal(loads, 0);
});

test("flattens nested route definitions while preserving parent layout paths", () => {
  const match = matchRoute(
    [
      {
        path: "/workspace",
        layout: component,
        children: [
          { path: "", component },
          { path: "teams/:teamId", component },
        ],
      },
    ],
    "https://myrid.test/workspace/teams/core",
  );
  assert.equal(match.status, "matched");
  assert.equal(match.pattern, "/workspace/teams/:teamId");
  assert.equal(match.params.teamId, "core");
});

test("rejects absolute nested paths and parent routes without a page or children", () => {
  assert.throws(
    () =>
      matchRoute(
        [{ path: "/workspace", children: [{ path: "/teams", component }] }],
        "/workspace/teams",
      ),
    /Nested route paths must be relative/,
  );
  assert.throws(
    () => matchRoute([{ path: "/empty" }], "/empty"),
    /exactly one of component or load/,
  );
});

test("extracts decoded parameters, query parameters, and hash fragments", () => {
  const match = matchRoute(
    [{ path: "/users/:id", component }],
    "https://myrid.test/users/alex%20lee?tab=activity&sort=recent#comments",
  );
  assert.equal(match.status, "matched");
  assert.equal(match.params.id, "alex lee");
  assert.equal(match.query.get("tab"), "activity");
  assert.equal(match.query.get("sort"), "recent");
  assert.equal(match.hash, "#comments");
});

test("applies base paths and returns not-found outside the base", () => {
  const routes = [
    { path: "/", component },
    { path: "/users/:id", component },
  ];
  const match = matchRoute(
    routes,
    "https://myrid.test/console/users/42/",
    "/console/",
  );
  assert.equal(match.status, "matched");
  assert.equal(match.path, "/users/42");
  assert.equal(match.params.id, "42");
  assert.equal(
    matchRoute(routes, "https://myrid.test/other/users/42", "/console").status,
    "not-found",
  );
});

test("reports unmatched paths as not-found and rejects equal-precedence overlap", () => {
  const routes = [{ path: "/users/:id", component }];
  assert.equal(
    matchRoute(routes, "https://myrid.test/missing").status,
    "not-found",
  );
  assert.throws(
    () =>
      matchRoute(
        [
          { path: "/users/:id", component },
          { path: "/:group/settings", component },
        ],
        "https://myrid.test/users/settings",
      ),
    /Ambiguous routes/,
  );
});

test("rejects malformed route definitions and encoded separators", () => {
  assert.throws(
    () => matchRoute([{ path: "users/:id", component }], "/users/1"),
    /absolute path/,
  );
  assert.throws(
    () => matchRoute([{ path: "/users/:id/:id", component }], "/users/1/2"),
    /duplicate route parameter/,
  );
  assert.throws(
    () => matchRoute([{ path: "/users/:id", component }], "/users/a%2Fb"),
    /encoded path separator/,
  );
});
