# Lauren Tan 的 Agent 工程实践 · 溯源索引

整理于 2026-12-28。收录 51 张卡片。英文短引见 [知识库](../data/knowledge.json) 的 `quote`。中文标题、摘要、场景、改写指令及演示均为项目编辑提炼，具体执行方案不代表作者逐字建议。

## 播客、对谈与技术分享

| 卡片 | 主题 | 发布日 | 原始出处 |
| --- | --- | --- | --- |
| LT-25 | 先复述要解决的问题 | 2026-12-03 | [Latent Space · Deep Dive on Grok Bot 1.0 · 17:31](https://latent.space/p/deep_dive_on_grok_bot_1_0_lauren_tan_matt_palmer_spacexsi/) |
| LT-26 | 让 Agent 看见执行结果 | 2026-10-02 | [Matt Pocock · LIVE: Poteto (creator of pstack) on shipping 1,000's of PR's a month at SpaceX · 16:14](https://www.youtube.com/watch?v=MN9dGgmLyso&t=974s) |
| LT-27 | 让路径携带约束信息 | 2026-12-16 | [Syntax #1064 · Stop writing markdown for your AI · 14:48](https://syntax.fm/show/1064/stop-writing-markdown-for-your-ai) |
| LT-28 | 把反复纠错写成检查 | 2026-11-14 | [AI Engineer CODE · All Code Is Slop (Except Mine) · 03:13](https://www.youtube.com/watch?v=O_zcc6Xl12g&t=193s) |
| LT-29 | 让报错指向修复方法 | 2026-11-14 | [AI Engineer CODE · All Code Is Slop (Except Mine) · 08:58](https://www.youtube.com/watch?v=O_zcc6Xl12g&t=538s) |
| LT-30 | 先验证单次执行质量 | 2026-11-14 | [AI Engineer CODE · All Code Is Slop (Except Mine) · 15:35](https://www.youtube.com/watch?v=O_zcc6Xl12g&t=935s) |
| LT-46 | 评审真实交付物 | 2026-11-14 | [Y Combinator · The Rise Of AI Coworkers · 26:29](https://www.youtube.com/watch?v=y1-9yeYLJUo&t=1589s) |
| LT-47 | 观察过程再决定授权范围 | 2026-09-27 | [Peter Yang · We Built Grok Bot. Here Are Our 14 Best Bots · 00:26](https://www.youtube.com/watch?v=xZ5TEaleUdg&t=26s) |
| LT-48 | 给稳定流程做版本管理 | 2026-11-20 | [Matt Palmer · Grok Bot Q&A with Lauren Tan · 18:40](https://www.youtube.com/watch?v=doLKqG8TefU&t=1120s) |
| LT-49 | 把反馈接到修复流程 | 2026-08-13 | [MTS · Are Agents About to Replace Software Engineering? · 12:42](https://www.youtube.com/watch?v=A63sedG-p5Q&t=762s) |
| LT-50 | 把审查与返工计入成本 | 2026-09-26 | [Perfology · How a SpaceX AI Engineer Builds a Team of AI Agents · 00:48](https://www.youtube.com/watch?v=7jeWwLvx0F0&t=48s) |
| LT-51 | 减少人工转述验证结果 | 2026-08-25 | [Lauren Tan XAi Grokbot · YouTube 录播 · 10:40](https://www.youtube.com/watch?v=Cmoh-yR-usA&t=640s) |

按节目或视频的发布页日期记录，时区可能造成一天差异。时间指向发言所在片段的起点，播客可按标题末尾的时间定位。为兼容 1.0 的四种枚举，技术演讲与录播归入 `interview`，原始形式见标题和下表。以下为文字核对路径，字幕可能保留口语重复或转录误差，复核请以原音为准。

| 卡片 | 文字核对路径 |
| --- | --- |
| LT-25 | Latent Space 发布方 [VTT](https://rss.beehiiv.com/podcasts/transcriptions/01a23f49-35b8-7e4b-966e-e7154afe9eb1.vtt) 第 112 段 |
| LT-26 | [Matt Pocock 直播逐字稿](https://mwolf.dev/library/live-poteto-creator-of-pstack-on-shipping-1-000-s-of-pr-s-a-month-at-spacex/live-poteto-creator-of-pstack-on-shipping-1-000-s-of-pr-s-a-month-at-spacex) |
| LT-27 | [Syntax 视频字幕摘录](https://speakernotes.dev/video/poteto-s-secret-to-quality-ai-code-oUxt3qG3QvE) |
| LT-28 至 LT-30 | [AI Engineer 演讲](https://ai.engineer/talks/O_zcc6Xl12g-all-code-is-slop-except-mine) 与[时间码摘录](https://speakernotes.dev/video/all-code-is-slop-except-mine-lauren-tan-spacexsi-O_zcc6Xl12g) |
| LT-46 | [YC 分角色逐字稿](https://ulisten.ai/channels/y-combinator/the-rise-of-ai-coworkers_y1-9yeYLJUo/transcript)，26:29 发言末尾 |
| LT-47 | [Peter Yang 节目开头分角色逐字稿](https://podcastrex.com/shows/behind-the-craft/we-built-grok-bot-here-are-our-14-best-bots-peng-zheng-lauren-tan/transcript)，00:26 为 Lauren，前面的关键帧案例为 Peng Zheng |
| LT-48 | [Matt Palmer 问答时间码摘录](https://poteto.fyi/en/interviews/grok-bot-q-and-a-with-lauren-tan/)，据第三方摘录，未独立听校 |
| LT-49 | [MTS 字幕](https://www.usetranscribe.io/yt/A63sedG-p5Q/agents-replace)，Benny 例子 |
| LT-50 | [Perfology 时间码摘录](https://poteto.fyi/en/interviews/how-a-spacex-ai-engineer-builds-a-team-of-ai-agents/)，据第三方摘录，未独立听校 |
| LT-51 | [录播文字稿](https://mikesblogdesign.com/grokbotteam/) 和[录播时间码](https://poteto.fyi/en/interviews/)，日期为转载日 |

另查 [Matt Palmer 与 Lauren 的 12 月 10 日对谈](https://www.youtube.com/watch?v=7_kbBlaCQ9k&t=2240s)及其[字幕](https://youtube2text.diguardia.org/v/software-factories-the-future-of-engineering-and-mindset-with-lauren-tan-7_kbBlaCQ9k)。37:20 讨论 UI 属性测试，与 LT-32、LT-40 相关。未单独确认该句说话人，仅列为延伸阅读。

## X 短帖与个人长文

[公开索引](https://poteto.fyi/en/sources/)用于发现线索。本次通过 FxTwitter 的公开帖子镜像核对 52 个不同的状态 ID、作者账号、UTC 日期与帖子内容，包含 8 篇 X 长文的发布帖。24 个状态直接用于卡片，其余 28 条列在补充表。未穷尽账号历史。原站可能要求登录。短帖标题是检索主题，X 长文使用原题并归为 `blog`。个人旧站 [Sugarpirate](https://sugarpirate.com/) 未取得可核验的相关原文。

| 卡片 | 主题 | 发布日 | 原始出处 |
| --- | --- | --- | --- |
| LT-13 | 查清历史设计动机 | 2026-09-09 | [The Complete Guide to pstack Pt. 2](https://x.com/poteto/status/2097732320606507506) |
| LT-14 | 从调用示例推导接口 | 2026-09-09 | [The Complete Guide to pstack Pt. 2](https://x.com/poteto/status/2097732320606507506) |
| LT-15 | 建立可搜索的功能地图 | 2026-08-31 | [The Complete Guide to pstack Pt. 1](https://x.com/poteto/status/2094457600259842065) |
| LT-16 | 每一阶段都能叫停 | 2026-06-24 | [Loops You Can Trust](https://x.com/poteto/status/2069824386283319343) |
| LT-17 | 固定可重复执行的步骤 | 2026-06-24 | [Loops You Can Trust](https://x.com/poteto/status/2069824386283319343) |
| LT-18 | 保留长任务的决策记录 | 2026-06-24 | [Loops You Can Trust](https://x.com/poteto/status/2069824386283319343) |
| LT-19 | 跨边界先定数据契约 | 2026-05-25 | [How I Use Cursor](https://x.com/poteto/status/2058975157503570132) |
| LT-20 | 用类型排除非法状态 | 2026-10-26 | [@poteto · Types and feedback for agents](https://x.com/poteto/status/2114626630429913383) |
| LT-21 | 用证据裁决评审意见 | 2026-11-03 | [@poteto · Adversarial reviews and verification](https://x.com/poteto/status/2117437607940681849) |
| LT-22 | 用对照实验筛选指令 | 2026-12-03 | [@poteto · Audit unstructured agent-facing text](https://x.com/poteto/status/2128595523787431957) |
| LT-23 | 用可运行样例验证想法 | 2026-11-14 | [@poteto · Come back with a demo](https://x.com/poteto/status/2121417335055831368) |
| LT-24 | 按需组建小型协作组 | 2026-10-31 | [@poteto · Managing a bot team](https://x.com/poteto/status/2116576229319233596) |
| LT-31 | 先交代必要上下文 | 2026-01-22 | [deepcoding](https://x.com/poteto/status/2014257661035094246) |
| LT-32 | 从旧缺陷提炼通用性质 | 2026-11-28 | [@poteto · Ambitious prompts for property tests](https://x.com/poteto/status/2126754224843473374) |
| LT-33 | 找准描述需求的术语 | 2026-12-02 | [@poteto · Vocabulary and imagination](https://x.com/poteto/status/2128224903812006072) |
| LT-34 | 抽象出状态迁移 | 2026-10-29 | [@poteto · Statechart and formal verification](https://x.com/poteto/status/2115880102601101414) |
| LT-35 | 让正确用法最省事 | 2026-10-16 | [@poteto · Building trust in agent work](https://x.com/poteto/status/2111133080526495985) |
| LT-36 | 避免变通补丁扩散 | 2026-11-14 | [@poteto · Quick fixes considered harmful](https://x.com/poteto/status/2121646643124809848) |
| LT-37 | 交接只讲新增进展 | 2026-10-10 | [@poteto · Catching up across parallel projects](https://x.com/poteto/status/2109024196760305861) |
| LT-38 | 让事件触发自动化 | 2026-12-01 | [@poteto · Event-based routines](https://x.com/poteto/status/2127826975704088770) |
| LT-39 | 写明证明的适用范围 | 2026-11-05 | [@poteto · Limits of formal methods](https://x.com/poteto/status/2118416074601545968) |
| LT-40 | 结合定向与随机操作 | 2026-10-06 | [@poteto · Automating release and QA](https://x.com/poteto/status/2107527180263829827) |
| LT-41 | 随产品更新验证工具 | 2026-07-30 | [@poteto · Maintaining verification skills](https://x.com/poteto/status/2082874054483255805) |
| LT-42 | 隔离并行运行环境 | 2026-08-13 | [@poteto · Cloud agents and worktrees](https://x.com/poteto/status/2087977008253071816) |
| LT-43 | 跨 PR 识别重复问题 | 2026-08-20 | [@poteto · Every team needs a gardener](https://x.com/poteto/status/2090546476464451907) |
| LT-44 | 观察失败后再加技能 | 2026-06-12 | [@poteto · Start with nothing](https://x.com/poteto/status/2065261102888575028) |
| LT-45 | 用例外教会工作流 | 2026-11-18 | [Automate Anything with Grok Bot](https://x.com/poteto/status/2123159537016533493) |

### 补充出处与筛选记录

| UTC 日期 | 主题与关联 |
| --- | --- |
| 2026-12-07 | [将自然语言留给判断任务 · LT-17、LT-28](https://x.com/poteto/status/2130043464859476063) |
| 2026-12-06 | [集中式软件工厂 · 组织观点](https://x.com/poteto/status/2129382835240710394) |
| 2026-12-05 | [定期维护代码库 · LT-43](https://x.com/poteto/status/2129302748898484386) |
| 2026-12-03 | [评估非结构化文本的代价 · LT-22](https://x.com/poteto/status/2128593148456898836) |
| 2026-12-02 | [用 reframe 学习术语 · LT-33](https://x.com/poteto/status/2128227297828421937) |
| 2026-11-30 | [High Output Management · 书目推荐](https://x.com/poteto/status/2127525487660683349) |
| 2026-11-29 | [在提示中要求实证 · LT-21](https://x.com/poteto/status/2127183911050690606) |
| 2026-11-24 | [说不清需求时重新表述 · LT-33](https://x.com/poteto/status/2125029185379008573) |
| 2026-11-08 | [音频实现示例 · 非通用方法](https://x.com/poteto/status/2119313623155888626) |
| 2026-11-08 | [按子系统建模并可视化 · LT-34](https://x.com/poteto/status/2119521036660314339) |
| 2026-11-06 | [确定性工程和令牌成本 · LT-17](https://x.com/poteto/status/2118613050462728659) |
| 2026-11-01 | [游戏开发中的 lint 和 TLA+ · LT-28、LT-34](https://x.com/poteto/status/2117043478140276847) |
| 2026-10-31 | [定时或订阅触发 · LT-38](https://x.com/poteto/status/2116580481236115933) |
| 2026-10-27 | [用机器人筛选社交消息 · 非编码案例](https://x.com/poteto/status/2115205951649423585) |
| 2026-10-15 | [pstack 介绍 · 项目背景](https://x.com/poteto/status/2110757066709356851) |
| 2026-10-14 | [将原则压缩为短技能 · LT-48](https://x.com/poteto/status/2110496830429839869) |
| 2026-10-13 | [写作与思考 · 个人偏好](https://x.com/poteto/status/2109885001584292091) |
| 2026-10-13 | [临时注释被照搬的风险 · LT-36](https://x.com/poteto/status/2110149626133438732) |
| 2026-10-12 | [用真实用户路径闭环验证 · LT-26、LT-51](https://x.com/poteto/status/2109436202554372476) |
| 2026-10-12 | [工程师能影响生成质量 · LT-35](https://x.com/poteto/status/2109699980248408574) |
| 2026-10-08 | [产量与工程影响 · 讨论背景](https://x.com/poteto/status/2108290818746528017) |
| 2026-10-04 | [纠正环境与重复错误 · LT-28、LT-35](https://x.com/poteto/status/2106542593656111276) |
| 2026-09-29 | [语音梳理后再复述 · LT-25](https://x.com/poteto/status/2104745542828122358) |
| 2026-09-29 | [先复述目标与问题 · LT-25](https://x.com/poteto/status/2104744961904394699) |
| 2026-09-25 | [X 长文 · Coding is dead, long live Coding · 编程体验随笔](https://x.com/poteto/status/2103571281014861957) |
| 2026-09-21 | [X 视频 · How I shipped 2,500 PRs · 仅核对发布帖](https://x.com/poteto/status/2102050467505430555) |
| 2026-09-08 | [pstack 0.15.0 · LT-03、LT-04](https://x.com/poteto/status/2097380152703615396) |
| 2026-01-23 | [X 长文 · Coding is Dead, Long Live Engineering · 工程角色变化](https://x.com/poteto/status/2014823103239749881) |

## pstack 公开技术文档

| 卡片 | 主题 | 发布日 | 原始出处 |
| --- | --- | --- | --- |
| LT-01 | 找到最早出错的地方 | 2026-11-16 | [pstack · Fix Root Causes](https://github.com/cursor/plugins/blob/2f87c854fe3e2fcda44ca86b46ede35aad3c46b7/pstack/skills/principle-fix-root-causes/SKILL.md) |
| LT-02 | 让回归用例先失败 | 2026-09-23 | [pstack · TDD Bug Fix](https://github.com/cursor/plugins/blob/b0b9c7a0baf8b6aa1d00bf77d4101e577d4ba411/pstack/skills/tdd/SKILL.md) |
| LT-03 | 测试可观察行为 | 2026-11-16 | [pstack · Test Behavior, Not Implementation](https://github.com/cursor/plugins/blob/2f87c854fe3e2fcda44ca86b46ede35aad3c46b7/pstack/skills/principle-test-behavior-not-implementation/SKILL.md) |
| LT-04 | 连续失败后检验共同假设 | 2026-11-16 | [pstack · Attack the Premise](https://github.com/cursor/plugins/blob/2f87c854fe3e2fcda44ca86b46ede35aad3c46b7/pstack/skills/principle-attack-the-premise/SKILL.md) |
| LT-05 | 让中断后的重试安全 | 2026-11-16 | [pstack · Make Operations Idempotent](https://github.com/cursor/plugins/blob/2f87c854fe3e2fcda44ca86b46ede35aad3c46b7/pstack/skills/principle-make-operations-idempotent/SKILL.md) |
| LT-06 | 逐步交付可验证的小改动 | 2026-11-16 | [pstack · Sequence work into verifiable units](https://github.com/cursor/plugins/blob/2f87c854fe3e2fcda44ca86b46ede35aad3c46b7/pstack/skills/principle-sequence-verifiable-units/SKILL.md) |
| LT-07 | 把校验放在系统边界 | 2026-11-16 | [pstack · Boundary Discipline](https://github.com/cursor/plugins/blob/2f87c854fe3e2fcda44ca86b46ede35aad3c46b7/pstack/skills/principle-boundary-discipline/SKILL.md) |
| LT-08 | 先看测量噪声 | 2026-11-16 | [pstack · Explain the Number](https://github.com/cursor/plugins/blob/2f87c854fe3e2fcda44ca86b46ede35aad3c46b7/pstack/skills/principle-explain-the-number/SKILL.md) |
| LT-09 | 控制主线程上下文 | 2026-10-12 | [pstack · Guard the Context Window](https://github.com/cursor/plugins/blob/08bd59b37834550f5e8fa0bb5e8852204a7534cf/pstack/skills/principle-guard-the-context-window/SKILL.md) |
| LT-10 | 隔离并行写入 | 2026-11-16 | [pstack · Swarm](https://github.com/cursor/plugins/blob/2f87c854fe3e2fcda44ca86b46ede35aad3c46b7/pstack/skills/swarm/SKILL.md) |
| LT-11 | 比较并组合独立方案 | 2026-11-19 | [pstack · Arena](https://github.com/cursor/plugins/blob/dd24b6707267cd89c6621c4efc6fa91a1d0666ec/pstack/skills/arena/SKILL.md) |
| LT-12 | 检查改动之外的影响 | 2026-11-15 | [pstack · Blast radius](https://github.com/cursor/plugins/blob/bf0c7cd80abdbf7fe47b634978a7d1b4071f71a7/pstack/skills/blast-radius/SKILL.md) |

在 [pstack 自述](https://github.com/cursor/plugins/tree/main/pstack) 核对项目身份。各链接锁定 GitHub 账号 `poteto` 提交的具体文件版本，日期为该版本提交日，按书面技术资料归入 `blog`。可在对应页面搜索英文短引。这里引用的是公开技能文档，不能据此断言每行文字均由作者独自撰写。

## 追加资料

先确认原作者、发言人和日期，核对原句上下文，保留可定位的原始链接。重复观点在补充表关联现有 ID。新观点追加稳定 ID 和卡片，更新索引与日期，执行 `node src/validate.mjs` 和 `node --test`。离线测试检查结构和链接对应关系，无法代替原文核对。
