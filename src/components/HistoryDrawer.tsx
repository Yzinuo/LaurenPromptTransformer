import type { RewriteResult } from "../types/contracts";

interface HistoryDrawerProps {
  items: RewriteResult[];
  onSelect: (item: RewriteResult) => void;
  onCopy: (item: RewriteResult) => void;
  onClear: () => void;
}

export function HistoryDrawer({
  items,
  onSelect,
  onCopy,
  onClear,
}: HistoryDrawerProps) {
  return (
    <section className="drawer-section history-drawer" aria-label="最近改写历史">
      <div className="drawer-header">
        <span className="drawer-title">最近历史（最多 20 条）</span>
        {items.length > 0 ? (
          <button type="button" className="ghost-danger-btn" onClick={onClear}>
            清空历史
          </button>
        ) : null}
      </div>

      {items.length === 0 ? (
        <p className="drawer-empty">暂无历史记录，输入一句需求按回车开始润色。</p>
      ) : (
        <ul className="history-list">
          {items.slice(0, 20).map((item) => (
            <li key={item.id} className="history-item">
              <button
                type="button"
                className="history-load-btn"
                onClick={() => onSelect(item)}
              >
                <span className="history-raw">{item.raw_prompt}</span>
                <span className="history-headline">{item.headline}</span>
              </button>
              <button
                type="button"
                className="history-copy-btn"
                aria-label="复制该条历史"
                title="复制纯文本 Prompt"
                onClick={() => onCopy(item)}
              >
                复制
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
