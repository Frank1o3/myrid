import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";

import {
  analyzeFiles,
  classifyFile,
  countPhysicalLines,
  formatReport,
  isExcluded,
  loadPolicy,
} from "./check-file-sizes.mjs";

const policy = loadPolicy();

test("counts physical lines for empty, LF, CRLF, CR, and missing trailing newlines", () => {
  assert.equal(countPhysicalLines(Buffer.from("")), 0);
  assert.equal(countPhysicalLines(Buffer.from("one")), 1);
  assert.equal(countPhysicalLines(Buffer.from("one\n")), 1);
  assert.equal(countPhysicalLines(Buffer.from("one\r\n")), 1);
  assert.equal(countPhysicalLines(Buffer.from("\n")), 1);
  assert.equal(countPhysicalLines(Buffer.from("\r\n")), 1);
  assert.equal(countPhysicalLines(Buffer.from("one\ntwo")), 2);
  assert.equal(countPhysicalLines(Buffer.from("one\ntwo\n")), 2);
  assert.equal(countPhysicalLines(Buffer.from("one\r\ntwo\r\nthree")), 3);
  assert.equal(countPhysicalLines(Buffer.from("one\rtwo\r")), 2);
});

test("classifies every supported category with documented precedence", () => {
  assert.equal(classifyFile("AGENTS.md", policy), "agent_instructions");
  assert.equal(classifyFile(".github/copilot-instructions.md", policy), "agent_instructions");
  assert.equal(classifyFile("packages/myrid-runtime/test/runtime.test.mjs", policy), "tests");
  assert.equal(classifyFile("crates/myrid-compiler/tests/golden.rs", policy), "tests");
  assert.equal(classifyFile("crates/myrid-compiler/tests/golden/app.js", policy), "tests");
  assert.equal(classifyFile("tests/browser-smoke.html", policy), "tests");
  assert.equal(classifyFile("src/button.spec.tsx", policy), "tests");
  assert.equal(classifyFile("src/foo.test.d.ts", policy), "tests");
  assert.equal(classifyFile("packages/myrid-runtime/types/index.d.ts", policy), "types");
  assert.equal(classifyFile("packages/pkg/types/helpers.ts", policy), "types");
  assert.equal(classifyFile("examples/hello/src/myrid-jsx.d.ts", policy), "types");
  assert.equal(classifyFile("Cargo.toml", policy), "config");
  assert.equal(classifyFile("package.json", policy), "config");
  assert.equal(classifyFile(".editorconfig", policy), "config");
  assert.equal(classifyFile(".gitignore", policy), "config");
  assert.equal(classifyFile("docs/ARCHITECTURE.md", policy), "docs");
  assert.equal(classifyFile("README.md", policy), "docs");
  assert.equal(classifyFile("crates/myrid-compiler/src/graph.rs", policy), "rust");
  assert.equal(classifyFile("packages/myrid-runtime/src/index.js", policy), "ts_js");
  assert.equal(classifyFile("examples/hello/src/main.tsx", policy), "ts_js");
  assert.equal(classifyFile("integrations/fastapi/app.py", policy), "python");
  assert.equal(classifyFile("LICENSE", policy), null);
});

test("excludes generated directories, lockfiles, and binary extensions", () => {
  assert.equal(isExcluded("Cargo.lock", policy), true);
  assert.equal(isExcluded("package-lock.json", policy), true);
  assert.equal(isExcluded("examples/hello/dist/assets/app.js", policy), true);
  assert.equal(isExcluded("target/debug/myrid", policy), true);
  assert.equal(isExcluded("node_modules/pkg/index.js", policy), true);
  assert.equal(isExcluded("assets/logo.png", policy), true);
  assert.equal(isExcluded(".myrid/cache/state.json", policy), true);
  assert.equal(isExcluded("crates/myrid-compiler/src/graph.rs", policy), false);
});

test("reports warnings, hard-limit errors, and explicit exceptions accurately", () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "myrid-size-test-"));
  try {
    fs.mkdirSync(path.join(tmp, "src"), { recursive: true });
    fs.mkdirSync(path.join(tmp, "dist"), { recursive: true });
    fs.writeFileSync(path.join(tmp, "src/ok.ts"), "x\n".repeat(3));
    fs.writeFileSync(path.join(tmp, "src/warn.ts"), "x\n".repeat(6));
    fs.writeFileSync(path.join(tmp, "src/err.ts"), "x\n".repeat(12));
    fs.writeFileSync(path.join(tmp, "src/exc.ts"), "x\n".repeat(12));
    fs.writeFileSync(path.join(tmp, "src/exc_over.ts"), "x\n".repeat(16));
    fs.writeFileSync(path.join(tmp, "src/binary.ts"), Buffer.from([1, 2, 0, 3]));
    fs.writeFileSync(path.join(tmp, "dist/generated.js"), "x\n".repeat(50));

    const testPolicy = {
      ...policy,
      categories: {
        ...policy.categories,
        ts_js: { ...policy.categories.ts_js, warning: 5, hardLimit: 10 },
      },
      exceptions: [
        { path: "src/exc.ts", maxLines: 14, reason: "temporary fixture" },
        { path: "src/exc_over.ts", maxLines: 14, reason: "capped exception" },
      ],
    };

    const result = analyzeFiles(
      tmp,
      [
        "src/ok.ts",
        "src/warn.ts",
        "src/err.ts",
        "src/exc.ts",
        "src/exc_over.ts",
        "src/binary.ts",
        "dist/generated.js",
      ],
      testPolicy,
    );

    const statusByPath = Object.fromEntries(result.entries.map((entry) => [entry.path, entry.status]));
    assert.deepEqual(statusByPath, {
      "src/ok.ts": "OK",
      "src/warn.ts": "WARNING",
      "src/err.ts": "ERROR",
      "src/exc.ts": "EXCEPTION",
      "src/exc_over.ts": "ERROR",
    });
    assert.equal(result.excluded, 2);
    assert.equal(result.warnings, 1);
    assert.equal(result.exceptions, 1);
    assert.equal(result.errors, 2);

    const report = formatReport(result, testPolicy);
    assert.match(report, /WARNING/);
    assert.match(report, /EXCEPTION \(temporary fixture\)/);
    assert.match(report, /ERROR/);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});

test("rejects malformed exception policies", () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "myrid-policy-test-"));
  try {
    const badPath = path.join(tmp, "bad.json");
    fs.writeFileSync(
      badPath,
      JSON.stringify({
        ...policy,
        exceptions: [{ path: "src/big.rs", maxLines: 2500, reason: "" }],
      }),
    );
    assert.throws(() => loadPolicy(badPath), /non-empty reason/);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }
});
