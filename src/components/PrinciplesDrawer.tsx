import { useState, type ChangeEvent } from "react";
import { SOURCE_TYPE_LABELS, type PrincipleCard } from "../types/contracts";

interface PrinciplesDrawerProps {
  principles: PrincipleCard[];
  customCount: number;
  onOpenUrl: (url: string) => void;
  onImportJson: (jsonText: string) => Promise<number>;
}

export function PrinciplesDrawer({
  principles,
  customCount,
  onOpenUrl,
  onImportJson,
}: PrinciplesDrawerProps) {
  const [query, setQuery] = useState("");
  const [jsonText, setJsonText] = useState("");
  const [importStatus, setImportStatus] = useState<string | null>(null);
  const [importError, setImportError] = useState<string | null>(null);
  const [importing, setImporting] = useState(false);

  const filtered = principles.filter((card) => {
    const q = query.trim().toLowerCase();
    if (!q) return true;
    return (
      card.title_zh.toLowerCase().includes(q) ||
      card.title.toLowerCase().includes(q) ||
      card.core_idea.toLowerCase().includes(q) ||
      card.source_name.toLowerCase().includes(q)
    );
  });

  const handleImport = async () => {
    setImportStatus(null);
    setImportError(null);
    setImporting(true);
    try {
      const added = await onImportJson(jsonText);
      setImportStatus(`已成功导入 ${added} 条自定义心法`);
      setJsonText("");
    } catch (err) {
      setImportError(err instanceof Error ? err.message : String(err));
    } finally {
      setImporting(false);
    }
  };

  const handleFileChange = async (event: ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    if (!file) return;
    const text = await file.text();
    setJsonText(text);
    setImportError(null);
    setImportStatus(null);
  };

  return (
    <section className="drawer-section principles-drawer" aria-label="全部心法与扩展">
      <div className="drawer-header">
        <span className="drawer-title">
          心法库（共 {principles.length} 条{customCount > 0 ? ` · 含 ${customCount} 条扩展` : ""}）
        </span>
        <input
          type="search"
          className="drawer-search"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="筛选心法..."
          aria-label="筛选心法"
        />
      </div>

      <ul className="principle-list">
        {filtered.map((card) => (
          <li key={card.id} className="principle-item">
            <div className="reference-top">
              <span className="source-pill">{SOURCE_TYPE_LABELS[card.source_type]}</span>
              <span className="principle-id">{card.id}</span>
              <span className="reference-source-name">{card.source_name}</span>
            </div>
            <div className="reference-principle-title">{card.title_zh}</div>
            <p className="principle-core-idea">{card.core_idea}</p>
            <div className="reference-actions">
              <button
                type="button"
                className="ghost-link-btn"
                onClick={() => onOpenUrl(card.source_url)}
              >
                查看原文 ↗
              </button>
            </div>
          </li>
        ))}
      </ul>

      <div className="import-box">
        <div className="import-header">
          <label htmlFor="custom-principles-json" className="import-label">
            导入自定义心法 JSON
          </label>
          <label className="file-upload-btn">
            选择本地 JSON
            <input
              type="file"
              accept=".json,application/json"
              onChange={(e) => void handleFileChange(e)}
              hidden
            />
          </label>
        </div>
        <textarea
          id="custom-principles-json"
          aria-label="自定义心法 JSON"
          className="import-textarea"
          rows={3}
          placeholder='粘贴扩展 JSON（数组或 { "principles": [...] }）'
          value={jsonText}
          onChange={(e) => setJsonText(e.target.value)}
        />
        <div className="import-footer">
          {importError ? (
            <span className="inline-error" role="alert">
              {importError}
            </span>
          ) : importStatus ? (
            <span className="inline-success" role="status">
              {importStatus}
            </span>
          ) : (
            <span className="import-hint">导入后会追加到本地心法库并参与后续润色</span>
          )}
          <button
            type="button"
            className="primary-mini-btn"
            disabled={importing || !jsonText.trim()}
            onClick={() => void handleImport()}
          >
            导入心法
          </button>
        </div>
      </div>
    </section>
  );
}
