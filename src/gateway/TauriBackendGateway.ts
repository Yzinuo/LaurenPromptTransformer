import { invoke } from "@tauri-apps/api/core";
import type { BackendGateway } from "./BackendGateway";
import {
  normalizeRewriteError,
  type AppSettings,
  type PrincipleCollection,
  type ProviderStatus,
  type RewriteRequest,
  type RewriteResult,
} from "../types/contracts";

export class TauriBackendGateway implements BackendGateway {
  async rewritePrompt(request: RewriteRequest): Promise<RewriteResult> {
    try {
      return await invoke<RewriteResult>("rewrite_prompt", { request });
    } catch (error) {
      throw normalizeRewriteError(error);
    }
  }

  async detectProviders(): Promise<ProviderStatus[]> {
    return invoke<ProviderStatus[]>("detect_providers");
  }

  async listPrinciples(): Promise<PrincipleCollection> {
    return invoke<PrincipleCollection>("list_principles");
  }

  async importCustomPrinciples(jsonText: string): Promise<number> {
    return invoke<number>("import_custom_principles", { jsonText });
  }

  async getSettings(): Promise<AppSettings> {
    return invoke<AppSettings>("get_settings");
  }

  async saveSettings(settings: AppSettings): Promise<void> {
    await invoke<void>("save_settings", { settings });
  }

  async listHistory(): Promise<RewriteResult[]> {
    return invoke<RewriteResult[]>("list_history");
  }

  async clearHistory(): Promise<void> {
    await invoke<void>("clear_history");
  }

  async openExternalUrl(url: string): Promise<void> {
    await invoke<void>("open_external_url", { url });
  }
}
