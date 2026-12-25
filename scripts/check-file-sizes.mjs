#!/usr/bin/env node
// @ts-check
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const DEFAULT_POLICY_PATH = path.join(
  path.dirname(fileURLToPath(import.meta.url)),
  "file-size-policy.json",
);

/**
 * Normalize a repository-relative path to POSIX forward slashes.
 *
 * @param {string} filePath
 * @returns {string}
 */
export function normalizePath(filePath) {
  return filePath.replaceAll("\\", "/").replace(/^\.\//, "");
}

/**
 * Load and validate the centralized JSON policy.
 *
 * @param {string} [policyPath]
 */
export function loadPolicy(policyPath = DEFAULT_POLICY_PATH) {
  const raw = fs.readFileSync(policyPath, "utf8");
  const policy = JSON.parse(raw);
  if (!policy || typeof policy !== "object" || policy.schemaVersion !== 1) {
    throw new Error(`Invalid file-size policy schema in ${policyPath}`);
  }
  if (!Array.isArray(policy.classificationOrder) || !policy.categories) {
    throw new Error(`Policy in ${policyPath} must define categories and classificationOrder`);
  }
  for (const key of policy.classificationOrder) {
    const category = policy.categories[key];
    if (
      !category ||
      typeof category.warning !== "number" ||
      typeof category.hardLimit !== "number" ||
      category.warning > category.hardLimit
    ) {
      throw new Error(`Invalid threshold configuration for category "${key}"`);
    }
  }
  const exceptions = policy.exceptions ?? [];
  if (!Array.isArray(exceptions)) {
    throw new Error("Policy exceptions must be an array");
  }
  const seen = new Set();
  for (const entry of exceptions) {
    if (
      !entry ||
      typeof entry.path !== "string" ||
      entry.path.trim() === "" ||
      typeof entry.maxLines !== "number" ||
      !Number.isInteger(entry.maxLines) ||
      entry.maxLines <= 0 ||
      typeof entry.reason !== "string" ||
      entry.reason.trim() === ""
    ) {
      throw new Error(
        "Each policy exception requires non-empty path, positive integer maxLines, and non-empty reason",
      );
    }
    const normalized = normalizePath(entry.path);
    if (seen.has(normalized)) {
      throw new Error(`Duplicate policy exception for "${normalized}"`);
    }
    seen.add(normalized);
  }
  return policy;
}

/**
 * Count physical lines in a file buffer, including files without a trailing newline.
 * Handles LF, CRLF, and standalone CR line endings. Empty files have 0 lines.
 *
 * @param {Buffer} buffer
 * @returns {number}
 */
export function countPhysicalLines(buffer) {
  if (buffer.length === 0) return 0;
  let lines = 0;
  let index = 0;
  while (index < buffer.length) {
    const byte = buffer[index];
    if (byte === 10) {
      lines += 1;
      index += 1;
    } else if (byte === 13) {
      lines += 1;
      index += buffer[index + 1] === 10 ? 2 : 1;
    } else {
      index += 1;
    }
  }
  const last = buffer[buffer.length - 1];
  if (last !== 10 && last !== 13) {
    lines += 1;
  }
  return lines;
}

/**
 * Return true if a path is excluded by policy directories, prefixes, basenames, or extensions.
 *
 * @param {string} relPath
 * @param {any} policy
 * @returns {boolean}
 */
export function isExcluded(relPath, policy) {
  const normalized = normalizePath(relPath);
  const segments = normalized.split("/");
  const base = segments[segments.length - 1];
  const lowerBase = base.toLowerCase();
  const exclusions = policy.exclusions ?? {};

  for (const dir of exclusions.directorySegments ?? []) {
    if (segments.slice(0, -1).includes(dir)) return true;
  }
  for (const prefix of exclusions.pathPrefixes ?? []) {
    if (normalized.startsWith(prefix)) return true;
  }
  if ((exclusions.basenames ?? []).includes(base)) return true;
  for (const ext of exclusions.extensions ?? []) {
    if (lowerBase.endsWith(ext.toLowerCase())) return true;
  }
  return false;
}

/**
 * Return true if a buffer appears binary (contains a NUL byte).
 *
 * @param {Buffer} buffer
 * @returns {boolean}
 */
function isBinaryBuffer(buffer) {
  return buffer.includes(0);
}

/**
 * Match a normalized path against a single category rule.
 *
 * @param {string} normalized
 * @param {string} key
 * @param {any} rule
 * @returns {boolean}
 */
function matchesCategory(normalized, key, rule) {
  const segments = normalized.split("/");
  const base = segments[segments.length - 1];
  const dirs = segments.slice(0, -1);
  const lowerBase = base.toLowerCase();

  if (key === "agent_instructions") {
    if ((rule.exactPaths ?? []).includes(normalized)) return true;
    if ((rule.basenames ?? []).includes(base)) return true;
    const inDir = (rule.directorySegments ?? []).some((/** @type {string} */ d) => dirs.includes(d));
    const hasExt = (rule.extensions ?? []).some((/** @type {string} */ ext) =>
      lowerBase.endsWith(ext.toLowerCase()),
    );
    return inDir && hasExt;
  }

  if (key === "types") {
    if ((rule.suffixes ?? []).some((/** @type {string} */ suffix) => lowerBase.endsWith(suffix))) {
      return true;
    }
    const inDir = (rule.directorySegments ?? []).some((/** @type {string} */ d) => dirs.includes(d));
    const hasExt = (rule.extensions ?? []).some((/** @type {string} */ ext) =>
      lowerBase.endsWith(ext.toLowerCase()),
    );
    return inDir && hasExt;
  }

  if (key === "tests") {
    if ((rule.directorySegments ?? []).some((/** @type {string} */ d) => dirs.includes(d))) {
      return true;
    }
    return (rule.patterns ?? []).some((/** @type {string} */ pattern) =>
      new RegExp(pattern).test(normalized),
    );
  }

  if ((rule.basenames ?? []).includes(base)) return true;
  if ((rule.extensions ?? []).some((/** @type {string} */ ext) => lowerBase.endsWith(ext.toLowerCase()))) {
    return true;
  }
  return false;
}

/**
 * Deterministically classify a repository-relative path according to policy precedence.
 *
 * @param {string} relPath
 * @param {any} policy
 * @returns {string | null}
 */
export function classifyFile(relPath, policy) {
  const normalized = normalizePath(relPath);
  for (const key of policy.classificationOrder) {
    if (matchesCategory(normalized, key, policy.categories[key])) {
      return key;
    }
  }
  return null;
}

/**
 * List tracked and non-ignored untracked files via Git.
 *
 * @param {string} rootDir
 * @returns {string[]}
 */
export function listRepositoryFiles(rootDir) {
  let output;
  try {
    output = execFileSync("git", ["ls-files", "--cached", "--others", "--exclude-standard", "-z"], {
      cwd: rootDir,
      encoding: "utf8",
      maxBuffer: 32 * 1024 * 1024,
    });
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    throw new Error(`Failed to list repository files via git: ${detail}`);
  }
  return output.split("\0").filter(Boolean).sort();
}

/**
 * Analyze a list of repository-relative file paths against the given policy.
 *
 * @param {string} rootDir
 * @param {string[]} relPaths
 * @param {any} policy
 */
export function analyzeFiles(rootDir, relPaths, policy) {
  const exceptionMap = new Map(
    (policy.exceptions ?? []).map((/** @type {any} */ entry) => [normalizePath(entry.path), entry]),
  );

  /** @type {Array<{path: string, category: string, lines: number, warning: number, hardLimit: number, status: "OK" | "WARNING" | "ERROR" | "EXCEPTION", reason?: string}>} */
  const entries = [];
  let excluded = 0;
  let unclassified = 0;
  let warnings = 0;
  let errors = 0;
  let exceptions = 0;

  for (const rawPath of relPaths) {
    const relPath = normalizePath(rawPath);
    if (isExcluded(relPath, policy)) {
      excluded += 1;
      continue;
    }
    const fullPath = path.join(rootDir, relPath);
    if (!fs.existsSync(fullPath)) continue;
    const stat = fs.lstatSync(fullPath);
    if (!stat.isFile()) continue;

    const category = classifyFile(relPath, policy);
    if (category === null) {
      unclassified += 1;
      continue;
    }

    const buffer = fs.readFileSync(fullPath);
    if (isBinaryBuffer(buffer)) {
      excluded += 1;
      continue;
    }

    const lines = countPhysicalLines(buffer);
    const rule = policy.categories[category];
    const exception = exceptionMap.get(relPath);
    /** @type {"OK" | "WARNING" | "ERROR" | "EXCEPTION"} */
    let status = "OK";
    /** @type {string | undefined} */
    let reason;

    if (exception) {
      if (lines > exception.maxLines) {
        status = "ERROR";
        reason = `exceeds exception maxLines ${exception.maxLines} (${exception.reason})`;
        errors += 1;
      } else if (lines > rule.hardLimit) {
        status = "EXCEPTION";
        reason = exception.reason;
        exceptions += 1;
      } else if (lines > rule.warning) {
        status = "WARNING";
        warnings += 1;
      }
    } else if (lines > rule.hardLimit) {
      status = "ERROR";
      errors += 1;
    } else if (lines > rule.warning) {
      status = "WARNING";
      warnings += 1;
    }

    entries.push({
      path: relPath,
      category,
      lines,
      warning: rule.warning,
      hardLimit: rule.hardLimit,
      status,
      reason,
    });
  }

  return { entries, excluded, unclassified, warnings, errors, exceptions };
}

/**
 * Format an analysis report grouped by policy category.
 *
 * @param {ReturnType<typeof analyzeFiles>} result
 * @param {any} policy
 * @returns {string}
 */
export function formatReport(result, policy) {
  const out = ["MYRID FILE SIZE ANALYSIS", ""];
  const number = new Intl.NumberFormat("en-US");

  for (const key of policy.classificationOrder) {
    const group = result.entries
      .filter((entry) => entry.category === key)
      .sort((left, right) => right.lines - left.lines || left.path.localeCompare(right.path));
    if (group.length === 0) continue;

    out.push(`${policy.categories[key].label}:`);
    const maxPath = Math.max(24, ...group.map((entry) => entry.path.length));
    for (const entry of group) {
      const ratio = `${number.format(entry.lines)} / ${number.format(entry.hardLimit)}`;
      const line = `  ${entry.path.padEnd(maxPath)}  ${ratio.padStart(15)}  ${entry.status}`;
      out.push(entry.reason ? `${line} (${entry.reason})` : line);
    }
    out.push("");
  }

  out.push("SUMMARY");
  out.push(`  Files inspected:  ${String(result.entries.length).padStart(4)}`);
  out.push(`  Excluded:         ${String(result.excluded).padStart(4)}`);
  out.push(`  Unclassified:     ${String(result.unclassified).padStart(4)}`);
  out.push(`  Exceptions:       ${String(result.exceptions).padStart(4)}`);
  out.push(`  Warnings:         ${String(result.warnings).padStart(4)}`);
  out.push(`  Errors:           ${String(result.errors).padStart(4)}`);
  return out.join("\n");
}

function parseArgs(argv) {
  let rootDir = process.cwd();
  let policyPath = DEFAULT_POLICY_PATH;
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--root" && argv[i + 1]) {
      rootDir = path.resolve(argv[i + 1]);
      i += 1;
    } else if (arg === "--policy" && argv[i + 1]) {
      policyPath = path.resolve(argv[i + 1]);
      i += 1;
    } else {
      throw new Error(`Unknown or incomplete argument: ${arg}`);
    }
  }
  return { rootDir, policyPath };
}

const isMain =
  process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);

if (isMain) {
  try {
    const { rootDir, policyPath } = parseArgs(process.argv.slice(2));
    const policy = loadPolicy(policyPath);
    const files = listRepositoryFiles(rootDir);
    const result = analyzeFiles(rootDir, files, policy);
    console.log(formatReport(result, policy));
    if (result.errors > 0) {
      process.exitCode = 1;
    }
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    console.error(`file-size-check: ${message}`);
    process.exitCode = 2;
  }
}
