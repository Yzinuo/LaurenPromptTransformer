import type { BackendGateway } from "./BackendGateway";
import {
  DEFAULT_APP_SETTINGS,
  type AppSettings,
  type DemoExample,
  type HydratedReference,
  type PrincipleCard,
  type PrincipleCollection,
  type ProviderStatus,
  type RewriteError,
  type RewriteRequest,
  type RewriteResult,
} from "../types/contracts";

export const FIXTURE_PRINCIPLES: PrincipleCard[] = [
  {
    id: "LT-01",
    title: "Fix the class of bug, not just the symptom",
    title_zh: "根治一类问题，而非只修表面症状",
    core_idea:
      "面对线上或本地缺陷，让 Agent 先复现并排查所有进入同一异常状态的路径，修掉共同根因并用回归测试锁死。",
    rewrite_rule:
      "将模糊的“修一下 bug”改写为：先复现 -> 定位所有共享同一根因的路径 -> 消除根因 -> 写能先复现失败、修复后通过的回归测试。",
    trigger_scenarios: ["bugfix", "crash", "regression"],
    source_type: "tweet",
    source_name: "X (@poteto) · Agent Debugging Thread",
    source_date: "2025-02-14",
    source_url: "https://x.com/poteto/status/1890420000000000001",
    quote:
      "Never ask an agent to patch one crash site. Ask it to reproduce the failure, eliminate the entire class of bug, and prove it with a regression test.",
    quote_zh:
      "不要只让 Agent 给单个崩溃点打补丁。要让它先复现失败、消灭整类缺陷，并用回归测试证明修复有效。",
  },
  {
    id: "LT-02",
    title: "Verify with concrete acceptance criteria before declaring done",
    title_zh: "先给可验证的完成标准，再让 Agent 动工",
    core_idea:
      "高质量 Agent Prompt 必须明确给出可运行的验证命令、边界条件与非目标，让 Agent 自己形成闭环自检。",
    rewrite_rule:
      "补充明确验收条件、需要覆盖的边界场景以及验证指令，避免 Agent 停留在“看起来写完了”。",
    trigger_scenarios: ["feature", "refactor", "verification"],
    source_type: "podcast",
    source_name: "Latent Space Podcast · Lauren Tan on Coding Agents",
    source_date: "2025-03-08",
    source_url: "https://www.latent.space/p/lauren-tan-poteto",
    quote:
      "Agents shine when the feedback loop is tight and objective. Give them the exact verification bar up front so they iterate until green.",
    quote_zh:
      "反馈闭环越紧、越客观，Agent 表现越好。把精确的验收标准前置，让它自己迭代到全绿。",
  },
  {
    id: "LT-03",
    title: "Constrain scope and state explicit non-goals",
    title_zh: "显式界定改动边界与非目标，防止过度发散",
    core_idea:
      "在让 Agent 重构或加功能前，清晰划定允许触碰的模块范围与禁止擅自修改的接口，防止顺手引入隐性破坏。",
    rewrite_rule:
      "在 Prompt 中显式说明改动边界、保持不变的公共契约以及分步验证方式。",
    trigger_scenarios: ["refactor", "architecture", "scope"],
    source_type: "blog",
    source_name: "poteto.dev · Practical Agent Prompting Notes",
    source_date: "2025-01-22",
    source_url: "https://poteto.dev/notes/agent-prompting",
    quote:
      "Small, well-bounded prompts outperform sweeping mandates. Tell the agent what not to touch so it stays surgical.",
    quote_zh:
      "小而边界清晰的 Prompt 远胜大而空的指令。明确告诉 Agent 哪些不要动，才能保证修改像外科手术一样精准。",
  },
];

export const FIXTURE_DEMO_EXAMPLES: DemoExample[] = [
  {
    raw_prompt: "修一下这个闪退",
    headline: "让这类闪退以后都不再发生。",
    body: "先复现这次闪退，找出所有会进入同一异常状态的路径，修掉共同根因。用回归测试验证原来的操作在修复前会触发闪退，修复后这些路径都能正常完成。",
    highlights: ["回归测试"],
    references: [
      {
        id: "LT-01",
        reason: "将笼统的“修一下闪退”升级为复现、排查同类路径、清除共同根因并补齐回归测试的闭环约束。",
      },
    ],
  },
];

export interface MockBackendGatewayOptions {
  settings?: Partial<AppSettings>;
  providers?: ProviderStatus[];
  principles?: PrincipleCard[];
  demoExamples?: DemoExample[];
  initialHistory?: RewriteResult[];
  delayMs?: number;
  simulatedError?: RewriteError | null;
}

export class MockBackendGateway implements BackendGateway {
  private settings: AppSettings;
  private providers: ProviderStatus[];
  private principles: PrincipleCard[];
  private demoExamples: DemoExample[];
  private customCount = 0;
  private history: RewriteResult[];
  private delayMs: number;
  private simulatedError: RewriteError | null;
  public openedUrls: string[] = [];
  public rewriteCalls: RewriteRequest[] = [];

  constructor(options: MockBackendGatewayOptions = {}) {
    this.settings = {
      ...DEFAULT_APP_SETTINGS,
      ...options.settings,
    };
    this.providers = options.providers ?? [
      {
        id: "api",
        label: "OpenAI 兼容 API",
        available: Boolean(this.settings.api_key || this.settings.api_preset === "ollama"),
        detail: this.settings.api_key
          ? `已配置 ${this.settings.api_preset}`
          : "尚未配置 API Key",
      },
      {
        id: "codex-cli",
        label: "Codex CLI",
        available: false,
        detail: "未检测到 codex 命令",
      },
      {
        id: "agy-cli",
        label: "AGY CLI",
        available: false,
        detail: "未检测到 agy 命令",
      },
      {
        id: "claude-cli",
        label: "Claude CLI",
        available: false,
        detail: "未检测到 claude 命令",
      },
    ];
    this.principles = [...(options.principles ?? FIXTURE_PRINCIPLES)];
    this.demoExamples = [...(options.demoExamples ?? FIXTURE_DEMO_EXAMPLES)];
    this.history = [...(options.initialHistory ?? [])];
    this.delayMs = options.delayMs ?? 180;
    this.simulatedError = options.simulatedError ?? null;
  }

  setSimulatedError(error: RewriteError | null): void {
    this.simulatedError = error;
  }

  private hydrateReferences(
    refs: Array<{ id: string; reason: string }>,
  ): HydratedReference[] {
    return refs.map((ref) => {
      const card =
        this.principles.find((item) => item.id === ref.id) ?? this.principles[0];
      return {
        principle_id: card.id,
        title_zh: card.title_zh,
        source_type: card.source_type,
        source_name: card.source_name,
        source_date: card.source_date,
        source_url: card.source_url,
        quote: card.quote,
        quote_zh: card.quote_zh,
        reason: ref.reason,
      };
    });
  }

  async rewritePrompt(request: RewriteRequest): Promise<RewriteResult> {
    this.rewriteCalls.push({ ...request });

    if (this.delayMs > 0) {
      await new Promise((resolve) => setTimeout(resolve, this.delayMs));
    }

    if (this.simulatedError) {
      throw this.simulatedError;
    }

    const seed = request.variation_seed ?? 0;
    const raw = request.raw_prompt.trim();
    const isEnglish =
      request.language_mode === "en" ||
      (request.language_mode === "auto" && /^[\x00-\x7F\s]+$/.test(raw));

    const providerUsed =
      request.provider_id === "api" || !request.provider_id
        ? this.settings.api_preset
        : request.provider_id;

    let result: RewriteResult;

    if (isEnglish) {
      const variants = [
        {
          headline: `Eliminate the root cause behind "${raw}" with verifiable proof.`,
          body: `Reproduce the issue first, audit every code path that can enter the same invalid state, and fix the shared root cause without widening scope. Add a regression test that fails before the fix and passes once every affected path succeeds.`,
          highlights: ["regression test", "root cause"],
        },
        {
          headline: `Scope "${raw}" tightly and lock behavior down with automated checks.`,
          body: `Identify the exact failing invariant and list explicit non-goals before editing. Implement the smallest surgical change, then run targeted verification tests to prove no adjacent workflows regress.`,
          highlights: ["non-goals", "verification tests"],
        },
      ];
      const chosen = variants[seed % variants.length];
      result = {
        id: `mock-${Date.now()}-${seed}`,
        created_at: new Date().toISOString(),
        raw_prompt: raw,
        headline: chosen.headline,
        body: chosen.body,
        highlights: chosen.highlights,
        references: this.hydrateReferences([
          {
            id: "LT-01",
            reason: "Reframes a vague fix into root-cause elimination plus regression proof.",
          },
          {
            id: "LT-02",
            reason: "Front-loads an objective verification bar so the agent iterates until green.",
          },
        ]),
        provider_used: providerUsed,
        is_demo: false,
      };
    } else {
      const variants = [
        {
          headline: "让这类问题以后都不再发生。",
          body: `围绕「${raw}」先稳定复现当前异常，排查所有会进入同一错误状态的调用路径，集中修复共同根因。最后补充回归测试，验证修复前必现失败、修复后所有路径与边界用例全部通过。`,
          highlights: ["共同根因", "回归测试"],
          refs: [
            {
              id: "LT-01",
              reason: "把单点修补升级为排查同类路径、消灭共同根因并用回归测试验证。",
            },
            {
              id: "LT-02",
              reason: "明确先红后绿的验收闭环，让 Agent 交付可验证结果。",
            },
          ],
        },
        {
          headline: "划清改动边界，用可验证标准一次做对。",
          body: `针对「${raw}」先列出允许修改的模块范围与明确非目标，避免顺手改动无关接口。按最小外科式改动实现目标后，执行针对性验收测试覆盖主流程与异常边界，直到全部通过再汇报完成。`,
          highlights: ["非目标", "验收测试"],
          refs: [
            {
              id: "LT-03",
              reason: "通过前置非目标与改动边界，防止 Agent 发散引入隐性回归。",
            },
            {
              id: "LT-02",
              reason: "要求以自动化测试通过作为完成定义，而非口头宣称完成。",
            },
          ],
        },
      ];
      const chosen = variants[seed % variants.length];
      result = {
        id: `mock-${Date.now()}-${seed}`,
        created_at: new Date().toISOString(),
        raw_prompt: raw,
        headline: chosen.headline,
        body: chosen.body,
        highlights: chosen.highlights,
        references: this.hydrateReferences(chosen.refs),
        provider_used: providerUsed,
        is_demo: false,
      };
    }

    this.history = [result, ...this.history].slice(0, 20);
    return result;
  }

  async detectProviders(): Promise<ProviderStatus[]> {
    return this.providers.map((provider) => {
      if (provider.id === "api") {
        const available = Boolean(
          this.settings.api_key.trim() || this.settings.api_preset === "ollama",
        );
        return {
          ...provider,
          available,
          detail: available
            ? `已配置 ${this.settings.api_preset}`
            : "尚未配置 API Key",
        };
      }
      return { ...provider };
    });
  }

  async listPrinciples(): Promise<PrincipleCollection> {
    return {
      principles: [...this.principles],
      demo_examples: [...this.demoExamples],
      custom_count: this.customCount,
    };
  }

  async importCustomPrinciples(jsonText: string): Promise<number> {
    let parsed: unknown;
    try {
      parsed = JSON.parse(jsonText);
    } catch {
      throw new Error("JSON 语法解析失败，请检查括号与引号格式。");
    }

    const rawCards = Array.isArray(parsed)
      ? parsed
      : parsed && typeof parsed === "object" && Array.isArray((parsed as { principles?: unknown }).principles)
        ? (parsed as { principles: unknown[] }).principles
        : null;

    if (!rawCards || rawCards.length === 0) {
      throw new Error("未找到有效的心法列表：请提供非空数组或包含 principles 数组的对象。");
    }

    const validCards: PrincipleCard[] = [];
    for (const [index, entry] of rawCards.entries()) {
      if (!entry || typeof entry !== "object") {
        throw new Error(`第 ${index + 1} 条心法格式无效：必须为 JSON 对象。`);
      }
      const item = entry as Partial<PrincipleCard>;
      const requiredFields: Array<keyof PrincipleCard> = [
        "id",
        "title",
        "title_zh",
        "core_idea",
        "rewrite_rule",
        "source_type",
        "source_name",
        "source_url",
      ];
      for (const field of requiredFields) {
        if (typeof item[field] !== "string" || !(item[field] as string).trim()) {
          throw new Error(`第 ${index + 1} 条心法缺少必填字段 "${field}"。`);
        }
      }
      validCards.push({
        id: item.id!.trim(),
        title: item.title!.trim(),
        title_zh: item.title_zh!.trim(),
        core_idea: item.core_idea!.trim(),
        rewrite_rule: item.rewrite_rule!.trim(),
        trigger_scenarios: Array.isArray(item.trigger_scenarios) ? item.trigger_scenarios : [],
        source_type: item.source_type!,
        source_name: item.source_name!.trim(),
        source_date: item.source_date?.trim() || "2025-01-01",
        source_url: item.source_url!.trim(),
        quote: item.quote?.trim() || "",
        quote_zh: item.quote_zh?.trim() || "",
      });
    }

    const existingIds = new Set(this.principles.map((p) => p.id));
    let added = 0;
    for (const card of validCards) {
      if (!existingIds.has(card.id)) {
        this.principles.push(card);
        existingIds.add(card.id);
        added += 1;
      }
    }
    this.customCount += added;
    return added;
  }

  async getSettings(): Promise<AppSettings> {
    return { ...this.settings };
  }

  async saveSettings(settings: AppSettings): Promise<void> {
    this.settings = { ...settings };
  }

  async listHistory(): Promise<RewriteResult[]> {
    return [...this.history];
  }

  async clearHistory(): Promise<void> {
    this.history = [];
  }

  async openExternalUrl(url: string): Promise<void> {
    this.openedUrls.push(url);
  }
}
