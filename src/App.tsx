import { useCallback, useEffect, useMemo, useRef, useState, type KeyboardEvent } from "react";
import turingIcon from "./assets/turing-icon.png";
import { HistoryDrawer } from "./components/HistoryDrawer";
import { PrinciplesDrawer } from "./components/PrinciplesDrawer";
import { ReferenceDrawer } from "./components/ReferenceDrawer";
import { SettingsDrawer } from "./components/SettingsDrawer";
import { WaveformIcon } from "./components/WaveformIcon";
import type { BackendGateway } from "./gateway/BackendGateway";
import { MockBackendGateway } from "./gateway/MockBackendGateway";
import { TauriBackendGateway } from "./gateway/TauriBackendGateway";
import {
  createTauriWindowBridge,
  isTauriRuntime,
  type WindowBridge,
} from "./gateway/WindowBridge";
import {
  DEFAULT_APP_SETTINGS,
  formatPurePromptText,
  normalizeRewriteError,
  type AppSettings,
  type DemoExample,
  type HydratedReference,
  type PrincipleCard,
  type ProviderStatus,
  type RewriteError,
  type RewriteErrorCode,
  type RewriteResult,
} from "./types/contracts";

const ERROR_CODE_LABELS: Record<RewriteErrorCode, string> = {
  AUTH_FAILED: "鉴权失败",
  RATE_LIMITED: "请求限流",
  NETWORK_ERROR: "网络异常",
  CLI_NOT_FOUND: "未找到 CLI",
  CLI_TIMEOUT: "执行超时",
  CLI_FAILED: "CLI 失败",
  PARSE_FAILED: "输出解析失败",
  UNCONFIGURED: "尚未配置",
  UNKNOWN: "润色失败",
};
import { renderHighlightedText } from "./utils/highlightText";

export type PanelMode =
  | "compact"
  | "references_open"
  | "history_open"
  | "principles_open"
  | "settings_open";

export interface AppProps {
  gateway?: BackendGateway;
  windowBridge?: WindowBridge;
}

function hydrateDemoResult(
  demo: DemoExample,
  principles: PrincipleCard[],
): RewriteResult {
  const references: HydratedReference[] = demo.references.map((ref) => {
    const card = principles.find((item) => item.id === ref.id);
    return {
      principle_id: ref.id,
      title_zh: card?.title_zh ?? ref.id,
      source_type: card?.source_type ?? "tweet",
      source_name: card?.source_name ?? "Lauren Tan (@poteto)",
      source_date: card?.source_date ?? "",
      source_url: card?.source_url ?? "https://x.com/poteto",
      quote: card?.quote ?? "",
      quote_zh: card?.quote_zh ?? "",
      reason: ref.reason,
    };
  });

  return {
    id: "demo-initial",
    created_at: new Date().toISOString(),
    raw_prompt: demo.raw_prompt,
    headline: demo.headline,
    body: demo.body,
    highlights: demo.highlights,
    references,
    provider_used: "demo",
    is_demo: true,
  };
}

export function App({ gateway: providedGateway, windowBridge: providedBridge }: AppProps) {
  const gateway = useMemo<BackendGateway>(() => {
    if (providedGateway) return providedGateway;
    return isTauriRuntime() ? new TauriBackendGateway() : new MockBackendGateway();
  }, [providedGateway]);

  const windowBridge = useMemo<WindowBridge>(
    () => providedBridge ?? createTauriWindowBridge(),
    [providedBridge],
  );

  const [settings, setSettings] = useState<AppSettings>(DEFAULT_APP_SETTINGS);
  const [providers, setProviders] = useState<ProviderStatus[]>([]);
  const [principles, setPrinciples] = useState<PrincipleCard[]>([]);
  const [customPrincipleCount, setCustomPrincipleCount] = useState(0);
  const [history, setHistory] = useState<RewriteResult[]>([]);
  const [inputValue, setInputValue] = useState("");
  const [lastRawPrompt, setLastRawPrompt] = useState("");
  const [variationSeed, setVariationSeed] = useState(0);
  const [result, setResult] = useState<RewriteResult | null>(null);
  const [panelMode, setPanelMode] = useState<PanelMode>("compact");
  const [loading, setLoading] = useState(false);
  const [copied, setCopied] = useState(false);
  const [rewriteError, setRewriteError] = useState<RewriteError | null>(null);

  const inputRef = useRef<HTMLTextAreaElement | null>(null);
  const cardRef = useRef<HTMLDivElement | null>(null);
  const copyTimerRef = useRef<number | null>(null);

  const hasAvailableProvider = useMemo(
    () => providers.some((provider) => provider.available),
    [providers],
  );

  useEffect(() => {
    let active = true;
    async function bootstrap() {
      const [loadedSettings, detectedProviders, collection, loadedHistory] = await Promise.all([
        gateway.getSettings(),
        gateway.detectProviders(),
        gateway.listPrinciples(),
        gateway.listHistory(),
      ]);
      if (!active) return;

      const activeAvailable = detectedProviders.some(
        (p) => p.id === loadedSettings.active_provider && p.available,
      );
      const firstReady = detectedProviders.find((p) => p.available);
      const effectiveSettings =
        !activeAvailable && firstReady
          ? { ...loadedSettings, active_provider: firstReady.id }
          : loadedSettings;

      setSettings(effectiveSettings);
      setProviders(detectedProviders);
      setPrinciples(collection.principles);
      setCustomPrincipleCount(collection.custom_count);
      setHistory(loadedHistory);

      const anyAvailable = Boolean(firstReady);
      if (!anyAvailable && collection.demo_examples.length > 0) {
        setResult(hydrateDemoResult(collection.demo_examples[0], collection.principles));
      }
    }
    void bootstrap();
    return () => {
      active = false;
    };
  }, [gateway]);

  useEffect(() => {
    const cleanups: Array<() => void> = [];
    if (windowBridge.onOpenSettings) {
      cleanups.push(windowBridge.onOpenSettings(() => setPanelMode("settings_open")));
    }
    if (windowBridge.onFocusInput) {
      cleanups.push(windowBridge.onFocusInput(() => inputRef.current?.focus()));
    }
    if (windowBridge.onPinChanged) {
      cleanups.push(
        windowBridge.onPinChanged((pinned) => {
          setSettings((prev) => ({ ...prev, pinned }));
        }),
      );
    }
    return () => {
      cleanups.forEach((fn) => fn());
    };
  }, [windowBridge]);

  useEffect(() => {
    const el = cardRef.current;
    if (!el || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (!entry) return;
      const targetHeight = Math.ceil(entry.contentRect.height) + 28;
      if (targetHeight > 120) {
        void windowBridge.resizeToContent(targetHeight);
      }
    });
    observer.observe(el);
    return () => observer.disconnect();
  }, [windowBridge]);

  useEffect(() => {
    return () => {
      if (copyTimerRef.current !== null) {
        window.clearTimeout(copyTimerRef.current);
      }
    };
  }, []);

  const executeRewrite = useCallback(
    async (rawPrompt: string, variationSeed: number) => {
      const trimmed = rawPrompt.trim();
      if (!trimmed || loading) return;

      setLoading(true);
      setRewriteError(null);
      setLastRawPrompt(trimmed);
      setVariationSeed(variationSeed);
      try {
        const nextResult = await gateway.rewritePrompt({
          raw_prompt: trimmed,
          language_mode: settings.language_mode,
          provider_id: settings.active_provider,
          variation_seed: variationSeed,
        });
        setResult(nextResult);
        const refreshedHistory = await gateway.listHistory();
        setHistory(refreshedHistory);
      } catch (err) {
        setRewriteError(normalizeRewriteError(err));
      } finally {
        setLoading(false);
      }
    },
    [gateway, loading, settings.active_provider, settings.language_mode],
  );

  const handleInputKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
      event.preventDefault();
      void executeRewrite(inputValue, 0);
    } else if (event.key === "Escape") {
      if (panelMode !== "compact") {
        setPanelMode("compact");
      } else if (!settings.pinned) {
        void windowBridge.hideWindow();
      }
    }
  };

  const handleCopy = async (targetResult: RewriteResult | null) => {
    if (!targetResult) return;
    const pureText = formatPurePromptText(targetResult);
    try {
      await navigator.clipboard.writeText(pureText);
    } catch {
      // Fallback for restricted environments
    }
    setCopied(true);
    if (copyTimerRef.current !== null) {
      window.clearTimeout(copyTimerRef.current);
    }
    copyTimerRef.current = window.setTimeout(() => {
      setCopied(false);
      if (!settings.pinned) {
        void windowBridge.hideWindow();
      }
    }, 650);
  };

  const handleReroll = () => {
    const promptToReroll = lastRawPrompt || result?.raw_prompt || inputValue;
    if (!promptToReroll.trim()) return;
    void executeRewrite(promptToReroll, variationSeed + 1);
  };

  const handleSelectHistory = (item: RewriteResult) => {
    setResult(item);
    setInputValue(item.raw_prompt);
    setLastRawPrompt(item.raw_prompt);
    setVariationSeed(0);
    setRewriteError(null);
    setPanelMode("compact");
  };

  const handleClearHistory = async () => {
    await gateway.clearHistory();
    setHistory([]);
  };

  const handleImportPrinciples = async (jsonText: string): Promise<number> => {
    const added = await gateway.importCustomPrinciples(jsonText);
    const refreshed = await gateway.listPrinciples();
    setPrinciples(refreshed.principles);
    setCustomPrincipleCount(refreshed.custom_count);
    return added;
  };

  const handleSaveSettings = async (nextSettings: AppSettings) => {
    await gateway.saveSettings(nextSettings);
    setSettings(nextSettings);
    await windowBridge.setAlwaysOnTop(nextSettings.pinned);
    const refreshedProviders = await gateway.detectProviders();
    setProviders(refreshedProviders);
  };

  const handleTogglePin = async () => {
    const nextSettings: AppSettings = { ...settings, pinned: !settings.pinned };
    await handleSaveSettings(nextSettings);
  };

  const handleRetryError = () => {
    const promptToRetry = lastRawPrompt || inputValue || result?.raw_prompt || "";
    if (!promptToRetry.trim()) return;
    void executeRewrite(promptToRetry, variationSeed);
  };

  const handleOpenExternal = (url: string) => {
    void gateway.openExternalUrl(url);
  };

  const togglePanel = (target: PanelMode) => {
    setPanelMode((prev) => (prev === target ? "compact" : target));
  };

  return (
    <main className="app-shell">
      <div ref={cardRef} className="glass-card" data-panel-mode={panelMode}>
        <header
          className="card-header"
          onMouseDown={(event) => {
            if ((event.target as HTMLElement).closest("input, textarea, button")) return;
            void windowBridge.startDragging();
          }}
        >
          <WaveformIcon loading={loading} />
          <textarea
            ref={inputRef}
            className="prompt-input"
            rows={1}
            value={inputValue}
            onChange={(event) => setInputValue(event.target.value)}
            onKeyDown={handleInputKeyDown}
            placeholder="再来一句..."
            aria-label="输入待润色的 Prompt"
          />
          <button
            type="button"
            className="brand-button"
            aria-label="打开设置"
            title={`九维图灵 · 设置 (${settings.hotkey})`}
            onClick={() => togglePanel("settings_open")}
          >
            <img src={turingIcon} alt="九维图灵" className="brand-icon" />
          </button>
        </header>

        <div className="card-divider" />

        {!hasAvailableProvider && providers.length > 0 ? (
          <div className="onboarding-banner" role="note">
            <span>当前展示内置示例 · 填入 DeepSeek Key 或启用本地 CLI 即可实时润色</span>
            <button
              type="button"
              className="onboarding-cta"
              onClick={() => setPanelMode("settings_open")}
            >
              配置 API Key
            </button>
          </div>
        ) : null}

        {rewriteError ? (
          <div className="error-banner" role="alert">
            <div className="error-copy">
              <span className="error-badge">{ERROR_CODE_LABELS[rewriteError.code]}</span>
              <span>{rewriteError.message}</span>
            </div>
            <div className="error-actions">
              <button
                type="button"
                className="error-action-btn"
                onClick={handleRetryError}
              >
                重试
              </button>
              <button
                type="button"
                className="error-action-btn is-secondary"
                onClick={() => setPanelMode("settings_open")}
              >
                前往设置
              </button>
            </div>
          </div>
        ) : null}

        {result ? (
          <section className="result-stage" aria-live="polite">
            <h1 className="result-headline">{result.headline}</h1>
            <p className="result-body">
              {renderHighlightedText(result.body, result.highlights)}
            </p>
          </section>
        ) : null}

        <footer className="card-footer">
          <div className="footer-left">
            <button
              type="button"
              className={`ref-trigger${panelMode === "references_open" ? " is-active" : ""}`}
              aria-expanded={panelMode === "references_open"}
              onClick={() => togglePanel("references_open")}
            >
              参考 ···
            </button>
            {result ? (
              <button
                type="button"
                className="subtle-action-btn"
                disabled={loading}
                onClick={handleReroll}
                title="基于同一输入重新润色一版"
              >
                换一版
              </button>
            ) : null}
            <button
              type="button"
              className={`subtle-action-btn${panelMode === "history_open" ? " is-active" : ""}`}
              aria-expanded={panelMode === "history_open"}
              onClick={() => togglePanel("history_open")}
            >
              历史
            </button>
            <button
              type="button"
              className={`subtle-action-btn${panelMode === "principles_open" ? " is-active" : ""}`}
              aria-expanded={panelMode === "principles_open"}
              onClick={() => togglePanel("principles_open")}
            >
              心法
            </button>
            <button
              type="button"
              className={`subtle-action-btn${settings.pinned ? " is-pinned" : ""}`}
              aria-pressed={settings.pinned}
              onClick={() => void handleTogglePin()}
              title={settings.pinned ? "取消钉住" : "钉住悬浮窗"}
            >
              {settings.pinned ? "已钉住" : "钉住"}
            </button>
          </div>

          <div className="footer-right">
            {copied ? (
              <span className="copied-toast" role="status">
                已复制
              </span>
            ) : null}
            <button
              type="button"
              className={`copy-button${copied ? " is-copied" : ""}`}
              aria-label="复制润色后的 Prompt"
              title="复制纯文本 Prompt"
              disabled={!result}
              onClick={() => void handleCopy(result)}
            >
              <svg
                width="17"
                height="17"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.9"
                strokeLinecap="round"
                strokeLinejoin="round"
                aria-hidden="true"
              >
                <rect x="9" y="9" width="11" height="11" rx="2.2" />
                <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
              </svg>
            </button>
          </div>
        </footer>

        {panelMode === "references_open" && result ? (
          <ReferenceDrawer
            references={result.references}
            onOpenUrl={handleOpenExternal}
          />
        ) : null}

        {panelMode === "history_open" ? (
          <HistoryDrawer
            items={history}
            onSelect={handleSelectHistory}
            onCopy={(item) => void handleCopy(item)}
            onClear={() => void handleClearHistory()}
          />
        ) : null}

        {panelMode === "principles_open" ? (
          <PrinciplesDrawer
            principles={principles}
            customCount={customPrincipleCount}
            onOpenUrl={handleOpenExternal}
            onImportJson={handleImportPrinciples}
          />
        ) : null}

        {panelMode === "settings_open" ? (
          <SettingsDrawer
            settings={settings}
            providers={providers}
            onSave={handleSaveSettings}
          />
        ) : null}
      </div>
    </main>
  );
}

export default App;
