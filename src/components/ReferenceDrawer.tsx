import { SOURCE_TYPE_LABELS, type HydratedReference } from "../types/contracts";

interface ReferenceDrawerProps {
  references: HydratedReference[];
  onOpenUrl: (url: string) => void;
}

export function ReferenceDrawer({ references, onOpenUrl }: ReferenceDrawerProps) {
  return (
    <section className="drawer-section references-drawer" aria-label="思想溯源参考">
      <div className="drawer-header">
        <span className="drawer-title">思想溯源 · Lauren Tan (@poteto)</span>
        <span className="drawer-meta">{references.length} 条依据</span>
      </div>
      {references.length === 0 ? (
        <p className="drawer-empty">本次改写暂无可展示的参考来源。</p>
      ) : (
        <ul className="reference-list">
          {references.map((ref) => (
            <li key={`${ref.principle_id}-${ref.source_url}`} className="reference-item">
              <div className="reference-top">
                <span className="source-pill">{SOURCE_TYPE_LABELS[ref.source_type]}</span>
                <span className="reference-source-name">{ref.source_name}</span>
                {ref.source_date ? (
                  <span className="reference-date">{ref.source_date}</span>
                ) : null}
              </div>
              <div className="reference-principle-title">{ref.title_zh}</div>
              {ref.quote_zh || ref.quote ? (
                <blockquote className="reference-quote">
                  {ref.quote_zh || ref.quote}
                </blockquote>
              ) : null}
              <p className="reference-reason">
                <span className="reason-label">应用理由：</span>
                {ref.reason}
              </p>
              <div className="reference-actions">
                <button
                  type="button"
                  className="ghost-link-btn"
                  onClick={() => onOpenUrl(ref.source_url)}
                >
                  查看原文 ↗
                </button>
              </div>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
