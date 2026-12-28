import { useEffect, useState } from "react";
import {
  API_PRESET_DEFAULTS,
  type ApiPreset,
  type AppSettings,
  type LanguageMode,
  type ProviderId,
  type ProviderStatus,
} from "../types/contracts";

interface SettingsDrawerProps {
  settings: AppSettings;
  providers: ProviderStatus[];
  onSave: (next: AppSettings) => Promise<void>;
}

const PROVIDER_ORDER: Array<{ id: ProviderId; fallbackLabel: string }> = [
  { id: "api", fallbackLabel: "OpenAI 兼容 API" },
  { id: "codex-cli", fallbackLabel: "Codex CLI" },
  { id: "agy-cli", fallbackLabel: "AGY CLI" },
  { id: "claude-cli", fallbackLabel: "Claude CLI" },
];

export function SettingsDrawer({
  settings,
  providers,
  onSave,
}: SettingsDrawerProps) {
  const [draft, setDraft] = useState<AppSettings>(settings);
  const [saving, setSaving] = useState(false);
  const [saveMessage, setSaveMessage] = useState<string | null>(null);
  const [saveError, setSaveError] = useState<string | null>(null);

  useEffect(() => {
    setDraft(settings);
  }, [settings]);

  const handlePresetChange = (preset: ApiPreset) => {
    const defaults = API_PRESET_DEFAULTS[preset];
    setDraft((prev) => ({
      ...prev,
      api_preset: preset,
      api_base_url: preset === "custom" ? prev.api_base_url : defaults.baseUrl,
      api_model: preset === "custom" ? prev.api_model : defaults.model,
    }));
  };

  const handleSubmit = async () => {
    setSaving(true);
    setSaveMessage(null);
    setSaveError(null);
    try {
      await onSave(draft);
      setSaveMessage("设置已保存");
    } catch (err) {
      setSaveError(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <section className="drawer-section settings-drawer" aria-label="设置">
      <div className="drawer-header">
        <span className="drawer-title">引擎与偏好设置</span>
        <span className="drawer-meta">九维图灵 · TuringPrompt</span>
      </div>

      <div className="settings-group">
        <span className="settings-group-label">首选 AI 通道</span>
        <div className="provider-grid" role="radiogroup" aria-label="首选 AI 通道">
          {PROVIDER_ORDER.map(({ id, fallbackLabel }) => {
            const status = providers.find((item) => item.id === id);
            const label = status?.label ?? fallbackLabel;
            const available = status?.available ?? false;
            return (
              <label
                key={id}
                className={`provider-option${draft.active_provider === id ? " is-selected" : ""}`}
              >
                <input
                  type="radio"
                  name="active-provider"
                  value={id}
                  checked={draft.active_provider === id}
                  onChange={() =>
                    setDraft((prev) => ({ ...prev, active_provider: id }))
                  }
                />
                <span className="provider-option-body">
                  <span className="provider-option-head">
                    <span>{label}</span>
                    <span
                      className={`status-dot${available ? " is-online" : ""}`}
                      title={status?.detail ?? ""}
                    >
                      {available ? "可用" : "未就绪"}
                    </span>
                  </span>
                  {status?.detail ? (
                    <span className="provider-option-detail">{status.detail}</span>
                  ) : null}
                </span>
              </label>
            );
          })}
        </div>
      </div>

      <div className="settings-group settings-grid-2">
        <label className="field-block">
          <span>API 预设</span>
          <select
            aria-label="API 预设"
            value={draft.api_preset}
            onChange={(e) => handlePresetChange(e.target.value as ApiPreset)}
          >
            {(Object.keys(API_PRESET_DEFAULTS) as ApiPreset[]).map((presetKey) => (
              <option key={presetKey} value={presetKey}>
                {API_PRESET_DEFAULTS[presetKey].label}
              </option>
            ))}
          </select>
        </label>

        <label className="field-block">
          <span>模型名称</span>
          <input
            type="text"
            aria-label="模型名称"
            value={draft.api_model}
            onChange={(e) =>
              setDraft((prev) => ({ ...prev, api_model: e.target.value }))
            }
            placeholder="deepseek-chat"
          />
        </label>
      </div>

      <div className="settings-group settings-grid-2">
        <label className="field-block">
          <span>Base URL</span>
          <input
            type="text"
            aria-label="Base URL"
            value={draft.api_base_url}
            onChange={(e) =>
              setDraft((prev) => ({ ...prev, api_base_url: e.target.value }))
            }
            placeholder="https://api.deepseek.com/v1"
          />
        </label>

        <label className="field-block">
          <span>API Key</span>
          <input
            type="password"
            aria-label="API Key"
            value={draft.api_key}
            onChange={(e) =>
              setDraft((prev) => ({ ...prev, api_key: e.target.value }))
            }
            placeholder={
              API_PRESET_DEFAULTS[draft.api_preset].requiresKey
                ? "sk-..."
                : "Ollama 本地通常可留空"
            }
          />
        </label>
      </div>

      <div className="settings-group settings-grid-3">
        <label className="field-block">
          <span>输出语言</span>
          <select
            aria-label="输出语言"
            value={draft.language_mode}
            onChange={(e) =>
              setDraft((prev) => ({
                ...prev,
                language_mode: e.target.value as LanguageMode,
              }))
            }
          >
            <option value="auto">跟随输入</option>
            <option value="zh">强制中文</option>
            <option value="en">强制英文</option>
          </select>
        </label>

        <label className="field-block">
          <span>全局快捷键</span>
          <input
            type="text"
            aria-label="全局快捷键"
            value={draft.hotkey}
            onChange={(e) =>
              setDraft((prev) => ({ ...prev, hotkey: e.target.value }))
            }
            placeholder="Alt+Space"
          />
        </label>

        <label className="field-block">
          <span>CLI 超时 (秒)</span>
          <input
            type="number"
            aria-label="CLI 超时"
            min={5}
            max={180}
            value={draft.cli_timeout_sec}
            onChange={(e) =>
              setDraft((prev) => ({
                ...prev,
                cli_timeout_sec: Math.max(5, Number(e.target.value) || 45),
              }))
            }
          />
        </label>
      </div>

      <div className="settings-row-inline">
        <label className="pin-checkbox-label">
          <input
            type="checkbox"
            checked={draft.pinned}
            onChange={(e) =>
              setDraft((prev) => ({ ...prev, pinned: e.target.checked }))
            }
          />
          <span>钉住悬浮窗（置顶常驻，失焦或复制后不自动收起）</span>
        </label>
      </div>

      <div className="settings-actions">
        <div>
          {saveError ? (
            <span className="inline-error" role="alert">
              {saveError}
            </span>
          ) : saveMessage ? (
            <span className="inline-success" role="status">
              {saveMessage}
            </span>
          ) : null}
        </div>
        <button
          type="button"
          className="primary-mini-btn"
          disabled={saving}
          onClick={() => void handleSubmit()}
        >
          保存设置
        </button>
      </div>

      <div className="settings-credit">
        九维图灵出品 · 思想源自 Lauren Tan (@poteto)
      </div>
    </section>
  );
}
