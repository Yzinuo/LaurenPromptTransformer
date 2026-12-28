import { readFileSync } from 'node:fs';
import { mergeLibrary, validateLibrary } from './contract.mjs';

function read(path) {
  return JSON.parse(readFileSync(path, 'utf8').replace(/^\uFEFF/, ''));
}

let path = new URL('../data/knowledge.json', import.meta.url);
try {
  let kb = read(path);
  validateLibrary(kb);
  for (path of process.argv.slice(2)) kb = mergeLibrary(kb, read(path));
  console.log('校验通过，共 ' + kb.principles.length + ' 张卡片，' + kb.demo_examples.length + ' 个演示。');
} catch (err) {
  console.error(String(path), err.message);
  process.exitCode = 1;
}
