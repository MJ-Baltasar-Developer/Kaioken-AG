import { expect, it } from 'vitest';
import { aiNote } from './aiNote';
import { emptyDraft } from './buildPrompt';

it('states only what is known, and leaves the rest to the student', () => {
  const note = aiNote({ ...emptyDraft('check'), idea: 'my essay about climate change' });
  expect(note).toContain('feedback on my own draft');
  expect(note).toContain('"my essay about climate change"');
  expect(note).toContain('AI tool: ____');
  expect(note).toContain('What I changed or checked myself: ____');
});
