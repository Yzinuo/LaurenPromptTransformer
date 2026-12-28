import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = new URL('../', import.meta.url);
const kb = JSON.parse(readFileSync(new URL('data/knowledge.json', root), 'utf8'));

test('every card has a linked entry in the research index', () => {
  const doc = readFileSync(new URL('docs/sources.md', root), 'utf8');
  for (const card of kb.principles) {
    assert.ok(doc.split('\n').some(line => line.includes(card.id) && line.includes(card.source_url)), card.id);
  }
});

test('offline CLI validates files and rejects conflicting imports', () => {
  const run = (...args) => spawnSync(process.execPath, ['src/validate.mjs', ...args],
    { cwd: fileURLToPath(root), encoding: 'utf8' });
  const ok = run();
  assert.equal(ok.status, 0, ok.stderr);
  assert.ok(ok.stdout.includes(String(kb.principles.length)));
  const duplicate = run('data/knowledge.json');
  assert.equal(duplicate.status, 1);
  assert.match(duplicate.stderr, /LT-01/);
});
