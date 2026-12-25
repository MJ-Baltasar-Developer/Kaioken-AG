import { useEffect, useState } from 'react';
import { MODES, type ModeId } from './modes';
import { emptyDraft, type Draft } from './domain/buildPrompt';

const KEY = 'kaioken-ag:1';
export type Change = Partial<Draft> | ((now: Draft) => Partial<Draft>);
interface Saved { mode: ModeId; drafts: Partial<Record<ModeId, Draft>> }

function load(): Saved {
  try {
    const saved = JSON.parse(sessionStorage.getItem(KEY) ?? '') as Saved;
    if (!MODES[saved.mode]) throw new Error('unknown mode');
    // Fills in anything a saved draft from an older version does not have.
    const drafts = Object.fromEntries(Object.entries(saved.drafts).filter(([id]) => id in MODES).map(([id, d]) => [id, { ...emptyDraft(id as ModeId), ...d }]));
    return { mode: saved.mode, drafts };
  } catch {
    return { mode: 'build', drafts: {} };
  }
}

/** One draft for each mode, so switching never loses anything. Kept in this tab only, and gone when it closes. */
export function useDrafts() {
  const [state, setState] = useState(load);
  useEffect(() => {
    try {
      sessionStorage.setItem(KEY, JSON.stringify(state));
    } catch {
      /* private windows can block storage; the app works without it */
    }
  }, [state]);
  const draft = state.drafts[state.mode] ?? emptyDraft(state.mode);
  return {
    draft,
    setMode: (mode: ModeId) => setState((s) => ({ ...s, mode })),
    /** Pass a function when the change depends on the current draft, so changes that arrive together all count. */
    update: (change: Change) =>
      setState((s) => {
        const now = s.drafts[s.mode] ?? emptyDraft(s.mode);
        return { ...s, drafts: { ...s.drafts, [s.mode]: { ...now, ...(typeof change === 'function' ? change(now) : change) } } };
      }),
  };
}
