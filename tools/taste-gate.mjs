#!/usr/bin/env node
// Runs the tasteskill gate (lint + in-browser inspect) against Shroudwright's UI,
// with the allowances recorded in taste.direction.json and nothing else.
//
//   node tools/taste-gate.mjs lint
//   node tools/taste-gate.mjs inspect [url]   (default http://localhost:1420, start `pnpm dev` first)
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';

const skill = process.env.TASTE_SKILL_DIR || join(homedir(), '.claude/skills/design-taste-frontend');
if (!existsSync(join(skill, 'scripts/lint.mjs'))) {
  console.error(`tasteskill not found at ${skill}. Set TASTE_SKILL_DIR.`);
  process.exit(2);
}
const direction = JSON.parse(readFileSync(new URL('../taste.direction.json', import.meta.url), 'utf8'));
const allowed = new Set(Object.keys(direction.allow));
const [mode = 'lint', target = 'http://localhost:1420'] = process.argv.slice(2);

if (mode === 'lint') {
  const run = spawnSync('node', [join(skill, 'scripts/lint.mjs'), 'src', '--json'], { encoding: 'utf8' });
  if (!run.stdout) { console.error(run.stderr); process.exit(2); }
  const { files, findings } = JSON.parse(run.stdout);
  const kept = findings.filter((f) => !allowed.has(f.id));
  const waived = findings.length - kept.length;
  console.log(`taste lint · ${files} files · ${waived} finding(s) waived by taste.direction.json`);
  for (const f of kept) console.log(`  ${f.level} [${f.id}] ${f.file}:${f.line}  ${f.match}\n      ${f.message}`);
  const fails = kept.filter((f) => f.level === 'FAIL').length;
  console.log(`RESULT: ${fails} FAIL, ${kept.length - fails} WARN`);
  process.exit(fails ? 1 : 0);
}

if (mode === 'inspect') {
  const args = [join(skill, 'scripts/inspect.mjs'), target, '--widths', direction.widths.join(','),
    '--allow', [...allowed].join(','), '--out', '.taste-skill/inspect'];
  const run = spawnSync('node', args, { stdio: 'inherit' });
  process.exit(run.status ?? 1);
}

console.error('usage: node tools/taste-gate.mjs lint | inspect [url]');
process.exit(2);
