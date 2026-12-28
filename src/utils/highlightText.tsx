import type { ReactNode } from "react";

function escapeRegExp(input: string): string {
  return input.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

export function renderHighlightedText(text: string, highlights: string[]): ReactNode {
  const uniqueTerms = Array.from(
    new Set(highlights.map((term) => term.trim()).filter(Boolean)),
  ).sort((a, b) => b.length - a.length);

  if (uniqueTerms.length === 0) {
    return text;
  }

  const pattern = new RegExp(`(${uniqueTerms.map(escapeRegExp).join("|")})`, "gi");
  const lowerSet = new Set(uniqueTerms.map((term) => term.toLowerCase()));
  const parts = text.split(pattern);

  return parts.map((part, index) => {
    if (lowerSet.has(part.toLowerCase())) {
      return (
        <mark key={`${part}-${index}`} className="highlight-term">
          {part}
        </mark>
      );
    }
    return <span key={index}>{part}</span>;
  });
}
