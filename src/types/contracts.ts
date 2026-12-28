export type SourceType = "tweet" | "podcast" | "blog" | "interview";

export interface PrincipleCard {
  id: string;
  title: string;
  title_zh: string;
  core_idea: string;
  rewrite_rule: string;
  trigger_scenarios: string[];
  source_type: SourceType;
  source_name: string;
  source_date: string;
  source_url: string;
  quote: string;
  quote_zh: string;
}

export interface DemoExampleReference {
  id: string;
  reason: string;
}

export interface DemoExample {
  raw_prompt: string;
  headline: string;
  body: string;
  highlights: string[];
  references: DemoExampleReference[];
}

export interface PrincipleCollection {
  principles: PrincipleCard[];
  demo_examples: DemoExample[];
  custom_count: number;
}

export type LanguageMode = "auto" | "zh" | "en";
export type ProviderId = "api" | "codex-cli" | "agy-cli" | "claude-cli";
export type ApiPreset = "deepseek" | "siliconflow" | "openai" | "ollama" | "custom";

export interface RewriteRequest {
  raw_prompt: string;
  language_mode: LanguageMode;
  provider_id?: ProviderId;
  variation_seed?: number;
}

export interface HydratedReference {
  principle_id: string;
  title_zh: string;
  source_type: SourceType;
  source_name: string;
  source_date: string;
  source_url: string;
  quote: string;
  quote_zh: string;
  reason: string;
}

export interface RewriteResult {
  id: string;
  created_at: string;
  raw_prompt: string;
  headline: string;
  body: string;
  highlights: string[];
  references: HydratedReference[];
  provider_used: string;
  is_demo: boolean;
}

export type RewriteErrorCode =
  | "AUTH_FAILED"
  | "RATE_LIMITED"
  | "NETWORK_ERROR"
  | "CLI_NOT_FOUND"
  | "CLI_TIMEOUT"
  | "CLI_FAILED"
  | "PARSE_FAILED"
  | "UNCONFIGURED"
  | "UNKNOWN";

export interface RewriteError {
  code: RewriteErrorCode;
  message: string;
  detail?: string;
}

export interface ProviderStatus {
  id: ProviderId;
  label: string;
  available: boolean;
  detail: string;
}

export interface AppSettings {
  active_provider: ProviderId;
  api_preset: ApiPreset;
  api_base_url: string;
  api_key: string;
  api_model: string;
  cli_timeout_sec: number;
  language_mode: LanguageMode;
  hotkey: string;
  pinned: boolean;
}

export const API_PRESET_DEFAULTS: Record<
  ApiPreset,
  { label: string; baseUrl: string; model: string; requiresKey: boolean }
> = {
  deepseek: {
    label: "DeepSeek",
    baseUrl: "https://api.deepseek.com/v1",
    model: "deepseek-chat",
    requiresKey: true,
  },
  siliconflow: {
    label: "硅基流动 (SiliconFlow)",
    baseUrl: "https://api.siliconflow.cn/v1",
    model: "deepseek-ai/DeepSeek-V3",
    requiresKey: true,
  },
  openai: {
    label: "OpenAI",
    baseUrl: "https://api.openai.com/v1",
    model: "gpt-4o-mini",
    requiresKey: true,
  },
  ollama: {
    label: "本地 Ollama",
    baseUrl: "http://127.0.0.1:11434/v1",
    model: "qwen2.5:14b",
    requiresKey: false,
  },
  custom: {
    label: "自定义 OpenAI 兼容",
    baseUrl: "",
    model: "",
    requiresKey: true,
  },
};

export const DEFAULT_APP_SETTINGS: AppSettings = {
  active_provider: "api",
  api_preset: "deepseek",
  api_base_url: API_PRESET_DEFAULTS.deepseek.baseUrl,
  api_key: "",
  api_model: API_PRESET_DEFAULTS.deepseek.model,
  cli_timeout_sec: 45,
  language_mode: "auto",
  hotkey: "Alt+Space",
  pinned: false,
};

export const SOURCE_TYPE_LABELS: Record<SourceType, string> = {
  tweet: "X 推文",
  podcast: "播客",
  blog: "博客",
  interview: "访谈",
};

export function isRewriteError(value: unknown): value is RewriteError {
  if (!value || typeof value !== "object") {
    return false;
  }
  const candidate = value as Partial<RewriteError>;
  return typeof candidate.code === "string" && typeof candidate.message === "string";
}

export function normalizeRewriteError(error: unknown): RewriteError {
  if (isRewriteError(error)) {
    return error;
  }
  if (typeof error === "string") {
    try {
      const parsed = JSON.parse(error) as unknown;
      if (isRewriteError(parsed)) {
        return parsed;
      }
    } catch {
      // plain string error
    }
    return { code: "UNKNOWN", message: error };
  }
  if (error instanceof Error) {
    return { code: "UNKNOWN", message: error.message };
  }
  return { code: "UNKNOWN", message: "发生未知错误，请重试或检查配置。" };
}

export function formatPurePromptText(result: Pick<RewriteResult, "headline" | "body">): string {
  const headline = result.headline.trim();
  const body = result.body.trim();
  if (!headline) return body;
  if (!body) return headline;
  return `${headline}\n\n${body}`;
}
