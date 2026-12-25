import { MODES, type ModeId, type Question } from '../modes';

/** Everything the person has typed and picked. */
export interface Draft {
  mode: ModeId;
  idea: string;
  work: string;
  picks: Record<string, string[]>;
  texts: Record<string, string>;
  /** Skip the plan or the coaching. */
  quick: boolean;
}
export type PartKind = 'own' | 'goal' | 'detail' | 'ending';
export interface Part {
  id: string;
  kind: PartKind;
  text: string;
  /** Why it helps. Always set, except for the person's own words. */
  why?: string;
  /** Stays on the same line as the part before it. */
  inline?: boolean;
}

export const emptyDraft = (mode: ModeId = 'build'): Draft => ({ mode, idea: '', work: '', picks: {}, texts: {}, quick: false });

export const activeQuestions = (d: Draft): Question[] => MODES[d.mode].questions.filter((q) => !q.onlyFor || d.picks.start?.includes(q.onlyFor));

/** The sentence an answer adds. Empty when the question was skipped. */
export function answerText(q: Question, d: Draft): string {
  const picked = d.picks[q.id] ?? [];
  const typed = (d.texts[q.id] ?? '').trim();
  if (q.say) return q.say(picked, typed);
  const lines = (q.options ?? []).filter((o) => picked.includes(o.label)).map((o) => o.adds);
  if (typed && q.wrap) {
    const line = q.wrap(typed);
    if (q.typedFirst) lines.unshift(/[\p{L}\p{N}]$/u.test(line) ? `${line}.` : line);
    else lines.push(line);
  }
  return lines.join(' ');
}

/** Builds the prompt in parts. The person's words are never changed, and the same answers always give the same prompt. */
export function buildPrompt(d: Draft): Part[] {
  const mode = MODES[d.mode];
  const plans = mode.group === 'antigravity' && !d.quick;
  const parts: Part[] = [];
  if (plans) parts.push({ id: 'plan', kind: 'ending', text: '/plan', why: 'Antigravity asks what is unclear and shows you a plan before it edits anything.' });
  parts.push({ id: 'idea', kind: 'own', text: d.idea, inline: plans });
  parts.push({ id: 'goal', kind: 'goal', ...mode.goal });
  for (const q of activeQuestions(d)) {
    const text = answerText(q, d);
    if (text) parts.push({ id: q.id, kind: 'detail', text, why: q.why });
  }
  parts.push({ id: d.quick ? 'quick' : 'full', kind: 'ending', ...(d.quick ? mode.quick : mode.full) });
  if (mode.takesWork) {
    parts.push(
      d.work.trim()
        ? { id: 'work', kind: 'own', text: `My draft:\n${d.work}` }
        : { id: 'later', kind: 'ending', text: 'I will paste my draft in my next message. Wait for it.', why: 'Stops the chatbot from guessing before it sees your work.' },
    );
  }
  return parts;
}

export const promptText = (parts: Part[]) => parts.map((p, i) => (i === 0 ? '' : p.inline ? ' ' : '\n') + p.text).join('');

/** How complete the prompt is, from 0 to 1. The idea is the first quarter, and the answers are the rest. */
export function power(d: Draft): number {
  if (!d.idea.trim()) return 0;
  const questions = activeQuestions(d);
  return 0.25 + 0.75 * (questions.filter((q) => answerText(q, d)).length / questions.length);
}
