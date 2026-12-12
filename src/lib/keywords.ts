// Finds game keywords (Ignite, Critical Hit, Chains...) in gem and item text
// so the app can explain them on hover, like the game does. The glossary
// comes from the game's own keyword popups (public/keywords.json, made by
// scripts/convert-keywords.py).

export interface TextPart {
  text: string;
  /** The glossary term this part matched, if any. */
  term?: string;
}

export interface Glossary {
  terms: Record<string, string>;
  /** Lower-case forms (with simple plurals and -ed/-ing forms) -> term. */
  forms: Map<string, string>;
  pattern: RegExp | null;
}

const escape = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

function formsOf(term: string): string[] {
  const t = term.toLowerCase();
  const out = new Set([t]);
  out.add(t + "s");
  out.add(t + "es");
  if (t.endsWith("e")) {
    out.add(t + "d");
    out.add(t.slice(0, -1) + "ing");
  } else {
    out.add(t + "ed");
    out.add(t + "ing");
  }
  if (t.endsWith("y")) out.add(t.slice(0, -1) + "ies");
  return [...out];
}

export function makeGlossary(terms: Record<string, string>): Glossary {
  const forms = new Map<string, string>();
  for (const term of Object.keys(terms)) {
    for (const f of formsOf(term)) if (!forms.has(f)) forms.set(f, term);
  }
  // Longest first so "Critical Hit" wins over "Hit".
  const all = [...forms.keys()].sort((a, b) => b.length - a.length);
  const pattern = all.length ? new RegExp(`\\b(${all.map(escape).join("|")})\\b`, "gi") : null;
  return { terms, forms, pattern };
}

/** Splits text into plain parts and parts that are glossary terms. */
export function splitKeywords(text: string, glossary: Glossary | null): TextPart[] {
  if (!glossary?.pattern || !text) return [{ text }];
  const parts: TextPart[] = [];
  let last = 0;
  for (const m of text.matchAll(glossary.pattern)) {
    const term = glossary.forms.get(m[0].toLowerCase());
    if (!term || m.index === undefined) continue;
    if (m.index > last) parts.push({ text: text.slice(last, m.index) });
    parts.push({ text: m[0], term });
    last = m.index + m[0].length;
  }
  if (last < text.length) parts.push({ text: text.slice(last) });
  return parts;
}
