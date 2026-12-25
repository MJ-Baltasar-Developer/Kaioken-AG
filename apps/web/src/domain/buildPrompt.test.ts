import { describe, expect, it } from 'vitest';
import { MODES, type ModeId } from '../modes';
import { activeQuestions, buildPrompt, emptyDraft, power, promptText, type Draft } from './buildPrompt';

const draft = (mode: ModeId, more: Partial<Draft> = {}): Draft => ({ ...emptyDraft(mode), idea: 'make a login page', ...more });
const text = (d: Draft) => promptText(buildPrompt(d));

describe('buildPrompt', () => {
  it('turns the betting app example into the agreed prompt', () => {
    expect(
      text(
        draft('build', {
          idea: 'an app that helps me pick my bets in NBA games',
          picks: { start: ['New project'], data: ['From the internet'], done: ['Check its answers'] },
          texts: { start: 'Rust and Python', done: 'it shows which team to bet on' },
        }),
      ),
    ).toBe(
      [
        '/plan an app that helps me pick my bets in NBA games',
        'Build only what I asked for, and keep it simple.',
        'This is a new project. Use Rust and Python, and keep the setup beginner-friendly.',
        'It needs real information from the internet. First find a free source and show me that it works. Never use made-up information without telling me.',
        'How I will know it works: it shows which team to bet on. Test its answers on examples where the right answer is already known, and tell me how often it was right.',
        'Ask me about anything unclear or missing, then show me the plan and wait for my OK. After that, build one part at a time and run it to check that it works. Explain each part in simple words, because I am learning.',
      ].join('\n'),
    );
  });

  it.each(Object.keys(MODES) as ModeId[])('keeps the words of the person exactly as typed: %s', (mode) => {
    const idea = 'paano po ba  gumagana ang <b>photosynthesis</b>??\n\nsalamat';
    for (const quick of [false, true]) {
      const parts = buildPrompt(draft(mode, { idea, quick }));
      expect(parts.find((p) => p.kind === 'own')?.text).toBe(idea);
      expect(promptText(parts)).toContain(idea);
    }
  });

  it.each(Object.keys(MODES) as ModeId[])('adds nothing for skipped questions, and explains every addition: %s', (mode) => {
    const parts = buildPrompt(draft(mode));
    expect(parts.some((p) => p.kind === 'detail')).toBe(false);
    for (const p of parts) if (p.kind !== 'own') expect(p.why).toBeTruthy();
  });

  it('starts with /plan only in Antigravity, and only when the plan is not skipped', () => {
    expect(text(draft('build'))).toMatch(/^\/plan make/);
    expect(text(draft('fix'))).toMatch(/^\/plan make/);
    expect(text(draft('build', { quick: true }))).toMatch(/^make/);
    expect(text(draft('explain'))).toMatch(/^make/);
  });

  it('suggests beginner tools only when none are named', () => {
    const pick = { picks: { start: ['New project'] } };
    expect(text(draft('build', pick))).toContain('Pick beginner-friendly tools');
    expect(text(draft('build', { ...pick, texts: { start: 'React.' } }))).toContain('Use React, and keep');
  });

  it('asks what to protect only for an existing project, and forgets it when that changes', () => {
    const d = draft('build', { picks: { start: ['My existing project'] }, texts: { keep: 'the sign-up page' } });
    expect(text(d)).toContain('Do not change: the sign-up page');
    expect(text({ ...d, picks: { start: ['New project'] } })).not.toContain('sign-up');
    expect(activeQuestions(d)).toHaveLength(4);
    expect(activeQuestions(draft('build'))).toHaveLength(3);
  });

  it('puts a pasted draft last, and says so when there is none', () => {
    expect(text(draft('check', { work: 'One.\nTwo.' }))).toMatch(/My draft:\nOne\.\nTwo\.$/);
    expect(text(draft('check'))).toContain('I will paste my draft in my next message');
  });
});

describe('power', () => {
  it('goes from 0 with nothing typed to 1 with everything answered', () => {
    expect(power(emptyDraft('fix'))).toBe(0);
    expect(power(draft('fix'))).toBe(0.25);
    expect(power(draft('fix', { texts: { now: 'a', want: 'b', spot: 'c' } }))).toBe(1);
    expect(power({ ...emptyDraft('fix'), texts: { now: 'a' } })).toBe(0);
  });
});
