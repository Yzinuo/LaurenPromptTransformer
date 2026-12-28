# Track 1 · 离线知识库与改写契约 1.0

九维图灵出品 · 思想源自 Lauren Tan (@poteto)

[需求 #1](https://github.com/Yzinuo/LaurenPromptTransformer/issues/1) · [数据与演示](../data/knowledge.json) · [溯源索引](sources.md) · [参考实现](../src/contract.mjs) · [解析语料](../fixtures/parse.json)

## 在仓库根目录运行

使用 Node.js 22.1+，无需安装依赖、联网或配置 API Key。最后一条为可选的本地导入检查。

```sh
node src/validate.mjs
node --test
node src/validate.mjs ./team.local.json
```

命令按参数顺序加载 JSON，支持 UTF-8 BOM。成功打印卡片和演示数量，失败返回退出码 1，错误中带文件及字段位置。校验不会写回文件。

## 一次完整调用

```js
import { readFileSync } from 'node:fs';
import { validateLibrary, buildSystemPrompt, parseRewrite } from './src/contract.mjs';

const kb = JSON.parse(readFileSync('data/knowledge.json', 'utf8'));
validateLibrary(kb);
const { raw_prompt, ...demo } = kb.demo_examples[0];
const system = buildSystemPrompt(kb, { language_mode: 'auto', variation_seed: 2 });
const messages = [{ role: 'system', content: system }, { role: 'user', content: raw_prompt }];
const preview = parseRewrite(JSON.stringify(demo), kb);
```

预览直接使用 `preview`。接入后端时把 `messages` 交给提供方，将返回的文本传入同一 `parseRewrite`。Rust 可以用 `include_str!` 打包 JSON，前端可以直接导入。传给 UI 的集合取 `principles`、`demo_examples`，内置预览的 `custom_count` 为 0。

## 数据与扩展

根对象包含 `schema_version: "1.0"`、`author: "Lauren Tan (@poteto)"`、`updated_at`、`principles` 和 `demo_examples`。日期用 YYYY-MM-DD。每张卡须具备下列字段。

| 字段 | 要求 |
| --- | --- |
| id | 无空白的唯一字符串，区分大小写，已发布 ID 保持稳定 |
| title、title_zh、core_idea、rewrite_rule | 英文标题、中文标题、提炼和改写指导，均为非空字符串 |
| trigger_scenarios | 至少一个非空场景字符串 |
| source_type | tweet、podcast、blog、interview 之一 |
| source_name、source_date、source_url | 具体出处、有效日期和不带用户名密码的 HTTPS 地址 |
| quote、quote_zh | 非空的原文短引和中文摘要 |

调用 `mergeLibrary(kb, JSON.parse(text))` 追加卡片。跨端优先使用卡片数组或 `{"principles":[...]}`，JS 也接受一张独立卡片对象。扩展只贡献卡片，内置元数据和演示保留。按文件顺序追加，返回深拷贝。字段不合格、与内置或先前条目重号都会拒绝整次导入。团队资料应使用自己的 ID 前缀，在来源名称中写清实际作者。扩展内容会进入系统指令，只导入可信文件。离线校验不能证明网址在线或引文真实。

## System Prompt 与模型输出

1. 用户原话独立放在 user 消息中。system 要求只改写、保持范围、只输出单个 JSON 对象。默认 `auto` 跟随输入主语言，`zh` 和 `en` 强制中文或英文，覆盖首句、正文与理由。
2. `variation_seed` 缺省或为 null 时省略变化要求。非负安全整数按余数 0、1、2、3 分别强调不变量、范围、验证、拆分。JS 还接受非空文字偏好。换一版应保留原目标。
3. 按加载顺序注入所有启用卡片，每行数据仅含 `id`、`title_zh`、`core_idea`、`rewrite_rule`、`trigger_scenarios`，整体序列化为紧凑 JSON 数组。
4. `headline` 是一句核心指令，`body` 用 2–4 句说明执行与验证。`highlights` 取 1–3 个不同的正文精确子串。`references` 取 1–3 条最相关的 `{id, reason}`。演示比原始输出多一个 `raw_prompt`。UI 对首句加粗、对高亮原词加下划线，所有文本按纯文本渲染。

## 容错解析与来源水合

先整体解析 JSON。整体已合法时直接检查形状，拒绝数组及空标题、空正文。否则按顺序尝试 JSON 或无语言围栏，再扫描日志里的平衡对象，忽略字符串内的转义和括号，跳过无完整首句和正文的日志对象。无法恢复时抛出 `code = PARSE_FAILED`。

保留首句和正文。列表缺失或类型错误按空列表处理。丢弃空白或非原文高亮、未知 ID 和无有效理由的引用。分别按首次有效出现去重，最多各取三项，无合法项时保持空数组。不要猜测或补造引用。

水合后只返回 `headline`、`body`、`highlights` 和 `references`。每条引用将已知 ID 映射为 `principle_id`，仅保留模型的 `reason`，从本地卡片拷贝 `title_zh`、`source_type`、`source_name`、`source_date`、`source_url`、`quote`、`quote_zh`。UI 仅从水合的 `source_url` 打开外链。引擎负责补充历史 ID、时间、原始输入、提供方及演示标志。

[黄金语料](../fixtures/parse.json) 中 `raw` 是提供方原始字符串。成功用例的 `expected` 表示过滤后、水合前的对象，测试应根据本地 ID 展开全部字段再比较。失败用例用 `error` 指明错误码。这样 Rust 和 JS 可以共用同一套输入和预期，无需复制可能漂移的出处。
