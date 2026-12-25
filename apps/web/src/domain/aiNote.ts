import type { Draft } from './buildPrompt';

/** A note a student can hand in with their work. It never claims what the app cannot know. */
export function aiNote(d: Draft): string {
  const purpose = d.mode === 'check' ? 'get feedback on my own draft' : 'help me understand a topic';
  return [`I used an AI tool to ${purpose}.`, `What I asked about: "${d.idea.trim()}"`, 'AI tool: ____', 'What I changed or checked myself: ____'].join('\n');
}
