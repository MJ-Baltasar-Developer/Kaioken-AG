import { useState } from 'react';
import { motion } from 'motion/react';
import { aiNote } from '../domain/aiNote';
import type { Draft } from '../domain/buildPrompt';
import { copyText } from '../copyText';
import { EXISTING, MODES } from '../modes';

const CHATBOTS = [['ChatGPT', 'https://chatgpt.com/'], ['Gemini', 'https://gemini.google.com/'], ['Claude, 18 and over', 'https://claude.ai/new']] as const;

export function NextSteps({ draft }: { draft: Draft }) {
  const [noted, setNoted] = useState(false);
  const antigravity = MODES[draft.mode].group === 'antigravity';
  const hasProject = draft.mode === 'fix' || draft.picks.start?.includes(EXISTING);
  return (
    <motion.section className="next" aria-label="What to do next" initial={{ opacity: 0, y: 16 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, transition: { duration: 0.1 } }} transition={{ type: 'spring', stiffness: 380, damping: 30 }}>
      {antigravity ? (
        <>
          <ol>
            <li>Open {hasProject ? 'your project folder' : 'an empty folder'} in Antigravity.</li>
            <li>Paste the prompt into the chat and send it.</li>
            <li>{draft.quick ? 'Try the result yourself before you ask for more.' : 'Answer its questions and read the plan. Then click Proceed.'}</li>
          </ol>
          <a className="link" href="https://antigravity.google/" target="_blank" rel="noopener noreferrer">Get Antigravity</a>
        </>
      ) : (
        <>
          <p>Paste it into a chatbot:</p>
          <p className="links">{CHATBOTS.map(([name, url]) => <a key={url} className="link" href={url} target="_blank" rel="noopener noreferrer">{name}</a>)}</p>
          <p>Does your teacher ask how you used AI?</p>
          <button type="button" className="link" onClick={async () => setNoted(await copyText(aiNote(draft)))}>{noted ? 'Note copied. Fill in the blanks' : 'Copy a note you can fill in'}</button>
        </>
      )}
    </motion.section>
  );
}
