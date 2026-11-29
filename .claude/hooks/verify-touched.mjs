// Verification gate. Silent exit 0 on pass; stderr + exit 2 on any failure (including git failure).
//   Stop hook (no args): touched = `git status --porcelain --untracked-files=all`;
//     runs `cargo clippy -p <crate> --all-targets -- -D warnings` (build.rs runs `fxc /WX /O3`) + UI `tsc --noEmit`.
//   Pre-commit (`--staged`, via .githooks/pre-commit): touched = staged files; also runs `cargo test -p <crate> --no-fail-fast`.
// A change to the root Cargo.toml / Cargo.lock counts as touching every crate.
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { homedir } from "node:os";

const root = process.env.CLAUDE_PROJECT_DIR || process.cwd();
const UI = "apps/flowscale-ui";
const staged = process.argv.includes("--staged");

function fail(msg) { process.stderr.write(msg); process.exit(2); }

let changed;
try {
  const args = staged ? ["diff", "--cached", "--name-only", "-z"] : ["status", "--porcelain", "--untracked-files=all", "-z"];
  const out = execFileSync("git", args, { cwd: root, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
  const parts = out.split("\0").filter(Boolean);
  // porcelain -z: "XY path", renames add the source path as the next entry (no XY prefix).
  changed = staged ? parts : parts.filter((p) => /^.. /.test(p)).map((p) => p.slice(3));
} catch (e) {
  fail(`## verify-touched: git failed, cannot resolve touched files\n${e.stderr || e.message}`);
}

const allCrates = readdirSync(join(root, "crates")).filter((c) => existsSync(join(root, "crates", c, "Cargo.toml")));
const workspaceTouched = changed.some((f) => f === "Cargo.toml" || f === "Cargo.lock");
const crates = workspaceTouched ? allCrates
  : [...new Set(changed.map((f) => f.match(/^crates\/([^/]+)\//)?.[1]).filter((c) => c && allCrates.includes(c)))];
const uiTouched = changed.some((f) => f.startsWith(UI + "/") && !/\/(node_modules|dist)\//.test(f));
if (!crates.length && !uiTouched) process.exit(0);

const env = { ...process.env, PATH: join(homedir(), ".cargo", "bin") + (process.platform === "win32" ? ";" : ":") + process.env.PATH };
const failures = [];
const run = (label, cmd, args) => {
  const r = spawnSync(cmd, args, { cwd: root, env, encoding: "utf8", maxBuffer: 64 << 20 });
  if (r.status !== 0) failures.push(`## ${label} failed (exit ${r.status})\n${r.error ? r.error.message : ""}${r.stdout}${r.stderr}`);
};

for (const c of crates) {
  run(`cargo clippy -p ${c}`, "cargo", ["clippy", "-p", c, "--all-targets", "--quiet", "--", "-D", "warnings"]);
  if (staged) run(`cargo test -p ${c}`, "cargo", ["test", "-p", c, "--no-fail-fast"]);
}
if (uiTouched) run("UI typecheck", process.execPath, [join(root, UI, "node_modules/typescript/bin/tsc"), "-p", join(root, UI), "--noEmit"]);

if (failures.length) fail(failures.join("\n\n"));
process.exit(0);
