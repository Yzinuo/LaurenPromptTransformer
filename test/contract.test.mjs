import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const read = path => JSON.parse(readFileSync(new URL(path, import.meta.url), 'utf8'));
const library = () => read('../data/knowledge.json');
const contract = () => import('../src/contract.mjs');

test('offline knowledge and previews', async () => {
  const kb = library();
  assert.ok(kb.principles.length >= 18);
  assert.ok(kb.demo_examples.length >= 3);
  const { validateLibrary, parseRewrite } = await contract();
  validateLibrary(kb);
  for (const demo of kb.demo_examples) {
    const result = parseRewrite(JSON.stringify(demo), kb);
    assert.deepEqual(result.highlights, demo.highlights);
    assert.deepEqual(result.references.map(r => r.principle_id), demo.references.map(r => r.id));
  }
});

test('asset validation rejects invalid provenance and broken previews', async () => {
  const { validateLibrary } = await contract();
  for (const [field, value] of Object.entries({
    source_url: 'http://example.org', source_date: '2026-02-29', source_type: 'other',
    quote: ' ', trigger_scenarios: [], id: library().principles[1].id,
  })) {
    const kb = library();
    kb.principles[0][field] = value;
    assert.throws(() => validateLibrary(kb), new RegExp(field));
  }
  const kb = library();
  kb.demo_examples[0].references[0].id = 'LT-999';
  assert.throws(() => validateLibrary(kb), /LT-999/);
  kb.demo_examples[0] = { ...library().demo_examples[0], highlights: ['absent'] };
  assert.throws(() => validateLibrary(kb), /highlights/);
});

test('extensions append atomically, hydrate and never alias built-ins', async () => {
  const { mergeLibrary, parseRewrite, buildSystemPrompt } = await contract();
  const kb = library();
  const extra = { ...kb.principles[0], id: 'TEAM-1', title_zh: '团队验证' };
  for (const extension of [[extra], { principles: [extra] }, extra]) {
    const merged = mergeLibrary(kb, extension);
    assert.deepEqual(merged.principles, [...kb.principles, extra]);
    assert.ok(buildSystemPrompt(merged).includes('TEAM-1'));
    const raw = { ...kb.demo_examples[0], references: [{ id: extra.id, reason: '验证' }] };
    assert.equal(parseRewrite(JSON.stringify(raw), merged).references[0].title_zh, extra.title_zh);
    merged.principles[0].trigger_scenarios.push('changed');
  }
  assert.throws(() => mergeLibrary(kb, [extra, extra]), /TEAM-1/);
  assert.throws(() => mergeLibrary(kb, [extra, kb.principles[0]]), /LT-01/);
  assert.throws(() => mergeLibrary(kb, [{ ...extra, quote: undefined }]), /principles\[0\].quote/);
  assert.deepEqual(kb, library());
});

test('prompt includes all compact cards, language and optional variation', async () => {
  const { buildSystemPrompt } = await contract();
  const kb = library();
  for (const [language_mode, instruction] of Object.entries({auto:'跟随输入语言', zh:'使用中文', en:'使用英文'})) {
    const prompt = buildSystemPrompt(kb, { language_mode, variation_seed: '侧重失败恢复' });
    for (const card of kb.principles) {
      for (const part of [card.id, card.title_zh, card.core_idea, card.rewrite_rule, ...card.trigger_scenarios]) {
        assert.ok(prompt.includes(part), part);
      }
      assert.ok(!prompt.includes(card.source_url));
    }
    assert.ok(prompt.includes(instruction));
    assert.ok(prompt.includes('侧重失败恢复'));
    assert.ok(prompt.includes('highlights') && prompt.includes('references'));
  }
  assert.throws(() => buildSystemPrompt(kb, { language_mode: 'other' }), /language_mode/);
});

test('numeric variation seeds follow the four engine angles', async () => {
  const { buildSystemPrompt } = await contract();
  const kb = library();
  for (const [variation_seed, angle] of ['不变量', '范围', '验证命令', '分步', '不变量'].entries()) {
    const prompt = buildSystemPrompt(kb, { variation_seed });
    assert.ok(prompt.includes('variation_seed=' + variation_seed));
    assert.ok(prompt.split('原则索引')[0].includes(angle));
  }
  assert.throws(() => buildSystemPrompt(kb, { variation_seed: -1 }), /variation_seed/);
});

for (const {name, raw, expected, error} of read('../fixtures/parse.json')) {
  test('rewrite / ' + name, async () => {
    const { parseRewrite } = await contract();
    const kb = library();
    if (error) return assert.throws(() => parseRewrite(raw, kb), { code: error });
    const references = expected.references.map(({id, reason}) => {
      const { title_zh, source_type, source_name, source_date, source_url, quote, quote_zh } =
        kb.principles.find(card => card.id === id);
      return { principle_id: id, title_zh, source_type, source_name, source_date, source_url, quote, quote_zh, reason };
    });
    assert.deepEqual(parseRewrite(raw, kb), { ...expected, references });
  });
}
