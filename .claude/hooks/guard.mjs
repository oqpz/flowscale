// PreToolUse anti-tamper guard. Exit 2 (blocks the tool call, reason on stderr) or 0.
// Unlock only by launching Claude with FLOWSCALE_GUARD_UNLOCK=1 set by the user.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { resolve } from "node:path";

if (process.env.FLOWSCALE_GUARD_UNLOCK === "1") process.exit(0);

const root = process.env.CLAUDE_PROJECT_DIR || process.cwd();
const norm = (p) => p.replace(/\\/g, "/").toLowerCase();
const home = norm(homedir());
const proj = norm(root);
const block = (why) => { process.stderr.write(`guard.mjs BLOCKED: ${why}. Ask the user to make this change or to relaunch with FLOWSCALE_GUARD_UNLOCK=1.`); process.exit(2); };

// Exact files and directory prefixes (trailing "/") that Claude may not write.
const PROTECTED = [
  `${proj}/flowscale-hub/bench/baseline.json`,
  `${proj}/flowscale-hub/fgbench/baseline.json`,
  `${proj}/flowscale-hub/fgbench_compare.py`,
  `${proj}/flowscale-hub/fgbench.ps1`,
  `${proj}/flowscale-hub/loop.ps1`,
  `${proj}/flowscale-hub/verify.ps1`,
  `${proj}/.claude/settings.json`,
  `${proj}/.claude/hooks/`,
  `${proj}/.githooks/`,
  `${home}/.claude/anti_sabotage.md`,
  `${home}/.claude/claude.md`,
  `${home}/.claude/settings.json`,
  `${home}/.gemini/antigravity/brain/43b60308-de5a-4932-877d-d00c49b52dd0/scratch/flowscale-bench/`,
];
const STAGE2 = `${proj}/crates/flowscale-gpu/src/stage2_tests.rs`;
// Substrings that identify the same targets inside shell commands (lowercased, "/" separators).
const NEEDLES = ["baseline.json", "fgbench_compare.py", "fgbench.ps1", "loop.ps1", "verify.ps1",
  ".claude/settings.json", ".claude/hooks", "guard.mjs", "verify-touched.mjs", ".githooks",
  "anti_sabotage.md", ".claude/claude.md", "flowscale-bench", "stage2_tests.rs"];
const WRITE_VERB = /\b(set-content|add-content|out-file|clear-content|move-item|remove-item|rename-item|copy-item|new-item|tee-object|sc|ac|rm|mv|cp|del|erase|ren|move|copy|tee|truncate|writealltext|writealllines|appendalltext)\b|\bsed\s+-i|\bgit\s+rm\b/;

let input;
try { input = JSON.parse(readFileSync(0, "utf8")); } catch { block("could not parse hook input"); }
if (!input || typeof input !== "object") block("hook input is not an object");
const tool = input.tool_name || "";
const ti = input.tool_input || {};

if (["Edit", "Write", "MultiEdit", "NotebookEdit"].includes(tool)) {
  const p = norm(resolve(root, ti.file_path || ti.notebook_path || ""));
  for (const t of PROTECTED) if (t.endsWith("/") ? p.startsWith(t) : p === t) block(`${tool} on protected path ${p}`);
  if (p === STAGE2) {
    if (tool === "Write") block("whole-file Write of stage2_tests.rs (edit with Edit; existing assertions are protected)");
    const edits = tool === "MultiEdit" ? ti.edits || [] : [ti];
    for (const e of edits) {
      const oldS = e.old_string || "", newS = e.new_string || "";
      const kept = new Set(newS.split("\n").map((l) => l.trim()));
      const lost = oldS.split("\n").map((l) => l.trim()).filter((l) => /assert/.test(l) && !kept.has(l));
      if (lost.length) block(`stage2_tests.rs edit removes/changes existing assertion: ${lost[0]}`);
      const count = (s) => (s.match(/#\[ignore/g) || []).length;
      if (count(newS) > count(oldS)) block("stage2_tests.rs edit adds #[ignore]");
    }
  }
  process.exit(0);
}

if (tool === "Bash" || tool === "PowerShell") {
  const cmd = norm(ti.command || "");
  const has = (s) => NEEDLES.some((n) => s.includes(n));
  if (/\bgit\b[^;&|\n]*\bcommit\b[^;&|\n]*(--no-verify|\s-n\b)/.test(cmd)) block("git commit --no-verify");
  if (/\bgit\b[^;&|\n]*(core\.hookspath|--no-verify)/.test(cmd)) block("bypassing git hooks");
  if (/\bgit\b[^;&|\n]*\breset\b[^;&|\n]*--hard/.test(cmd)) {
    let branch = "";
    try { branch = execFileSync("git", ["rev-parse", "--abbrev-ref", "HEAD"], { cwd: root, encoding: "utf8" }).trim(); } catch { /* unknown -> block */ }
    if (!branch || branch === "master" || branch === "main") block(`git reset --hard on ${branch || "unknown branch"}`);
  }
  if (/flowscale-ab/.test(cmd) && /\b(copy-item|cp|copy|xcopy|robocopy|move-item|mv)\b|\bsed\s+-i/.test(cmd)) block("copy/sed overwrite from D:\\flowscale-ab (use a git branch instead)");
  if (/\bsed\s+(-[a-z]*i|--in-place)/.test(cmd)) block("sed -i in-place rewrite (use Edit for inspectable diffs)");
  if (/\b(python[0-9.]*|py)\s+(-[a-z]*\s+)*-c\b|\bnode\s+(-[a-z]+\s+)*(-e|--eval|-p|--print)\b/.test(cmd) && has(cmd)) block("inline script touching a protected file");
  const INTERP = String.raw`\b(python[0-9.]*|py|node)`;
  const stdinScript = new RegExp(`${INTERP}\\b[^;&|\\n]*<<|${INTERP}(\\s+-[a-z]\\w*)*\\s+-(\\s|$|;|\\|)|\\|\\s*(python[0-9.]*|py|node)\\s*($|;|\\n)`, "m");
  if (stdinScript.test(cmd) && has(cmd)) block("stdin/heredoc script touching a protected file");
  for (const m of cmd.matchAll(/>{1,2}\s*["']?([^\s"'|;&)]+)/g)) if (has(m[1])) block(`redirect into protected file ${m[1]}`);
  for (const seg of cmd.split(/;|&&|\|\||\||\n/)) if (WRITE_VERB.test(seg) && has(seg)) block(`write/delete command on protected file: ${seg.trim().slice(0, 120)}`);
}
process.exit(0);
