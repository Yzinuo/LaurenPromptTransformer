import type {
  AppSettings,
  PrincipleCollection,
  ProviderStatus,
  RewriteRequest,
  RewriteResult,
} from "../types/contracts";

export interface BackendGateway {
  rewritePrompt(request: RewriteRequest): Promise<RewriteResult>;
  detectProviders(): Promise<ProviderStatus[]>;
  listPrinciples(): Promise<PrincipleCollection>;
  importCustomPrinciples(jsonText: string): Promise<number>;
  getSettings(): Promise<AppSettings>;
  saveSettings(settings: AppSettings): Promise<void>;
  listHistory(): Promise<RewriteResult[]>;
  clearHistory(): Promise<void>;
  openExternalUrl(url: string): Promise<void>;
}
