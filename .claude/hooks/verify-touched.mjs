// Stop hook: cargo check touched crates + UI typecheck. Silent exit 0 on pass; stderr + exit 2 on failure.
// Change detection: `git status --porcelain`; when the project is not a git repo (D:\flowscale today),
// fall back to files modified since the last passing run (stamp file). First run with no stamp just records it.
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { homedir } from "node:os";

const root = process.env.CLAUDE_PROJECT_DIR || process.cwd();
const UI = "apps/flowscale-ui";
const stamp = join(root, ".claude", "hooks", ".verify-stamp");
const SKIP = new Set(["target", "node_modules", "dist", ".git"]);

function gitChanged() {
  try {
    const out = execFileSync("git", ["status", "--porcelain"], { cwd: root, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });
    return out.split("\n").filter(Boolean).map((l) => l.slice(3).split(" -> ").pop().replace(/"/g, ""));
  } catch {
    return null; // git missing or not a repo
  }
}

function mtimeChanged() {
  if (!existsSync(stamp)) return null;
  const since = statSync(stamp).mtimeMs;
  const hits = [];
  const walk = (dir) => {
    for (const e of readdirSync(dir, { withFileTypes: true })) {
      if (SKIP.has(e.name)) continue;
      const p = join(dir, e.name);
      if (e.isDirectory()) walk(p);
      else if (statSync(p).mtimeMs > since) hits.push(relative(root, p).split(sep).join("/"));
    }
  };
  for (const d of ["crates", UI]) if (existsSync(join(root, d))) walk(join(root, d));
  return hits;
}

const usingGit = gitChanged();
const changed = usingGit ?? mtimeChanged();
if (changed === null) { writeFileSync(stamp, ""); process.exit(0); }

const crates = [...new Set(changed.map((f) => f.match(/^crates\/([^/]+)\//)?.[1]).filter(Boolean))];
const uiTouched = changed.some((f) => f.startsWith(UI + "/") && !/\/(node_modules|dist)\//.test(f));
if (!crates.length && !uiTouched) { if (!usingGit) writeFileSync(stamp, ""); process.exit(0); }

const env = { ...process.env, PATH: join(homedir(), ".cargo", "bin") + (process.platform === "win32" ? ";" : ":") + process.env.PATH };
const failures = [];
const run = (label, cmd, args) => {
  const r = spawnSync(cmd, args, { cwd: root, env, encoding: "utf8", maxBuffer: 64 << 20 });
  if (r.status !== 0) failures.push(`## ${label} failed\n${r.error ? r.error.message : ""}${r.stdout}${r.stderr}`);
};

for (const c of crates) if (existsSync(join(root, "crates", c, "Cargo.toml"))) run(`cargo check -p ${c}`, "cargo", ["check", "-p", c, "--all-targets", "--quiet"]);
if (uiTouched) run("UI typecheck", process.execPath, [join(root, UI, "node_modules/typescript/bin/tsc"), "-p", join(root, UI), "--noEmit"]);

if (failures.length) { process.stderr.write(failures.join("\n\n")); process.exit(2); }
if (!usingGit) writeFileSync(stamp, "");
process.exit(0);
