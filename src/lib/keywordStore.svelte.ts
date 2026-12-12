// The keyword glossary, loaded once from public/keywords.json when present.
import { makeGlossary, type Glossary } from "./keywords";
import { gameDataUrl } from "./gameData";

const state = $state<{ glossary: Glossary | null }>({ glossary: null });
let loading: Promise<void> | null = null;

export function loadKeywords(): Promise<void> {
  loading ??= (async () => {
    try {
      const res = await fetch(gameDataUrl("keywords.json"));
      if (!res.ok) return;
      const data = await res.json();
      if (data?.terms) state.glossary = makeGlossary(data.terms);
    } catch {
      // No glossary yet: text shows without explanations.
    }
  })();
  return loading;
}

export const glossary = () => state.glossary;
