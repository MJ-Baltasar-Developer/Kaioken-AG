import { AnimatePresence, motion } from 'motion/react';
import type { Question } from '../modes';
import { GrowingBox } from './GrowingBox';

interface Props { question: Question; picked: string[]; typed: string; answered: boolean; onPick: (label: string) => void; onType: (text: string) => void }

export function QuestionField({ question: q, picked, typed, answered, onPick, onType }: Props) {
  return (
    <motion.fieldset
      className="question"
      initial={{ opacity: 0, y: 14 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, y: -8, transition: { duration: 0.12 } }}
      transition={{ type: 'spring', stiffness: 420, damping: 34 }}
    >
      <legend>
        {q.ask}
        <AnimatePresence>
          {answered && (
            <motion.svg key="done" viewBox="0 0 24 24" role="img" aria-label="Answered" initial={{ scale: 0, rotate: -50 }} animate={{ scale: 1, rotate: 0 }} exit={{ scale: 0 }} transition={{ type: 'spring', stiffness: 600, damping: 18 }}>
              <circle cx="12" cy="12" r="12" />
              <path d="m6.5 12.5 3.6 3.6 7.2-7.6" />
            </motion.svg>
          )}
        </AnimatePresence>
      </legend>
      {q.tip && <p className="tip">{q.tip}</p>}
      {q.options && (
        <div className="options">
          {q.options.map((o) => (
            <button key={o.label} type="button" className="option" aria-pressed={picked.includes(o.label)} onClick={() => onPick(o.label)}>
              {o.label}
            </button>
          ))}
        </div>
      )}
      {q.hint && <GrowingBox id={`answer-${q.id}`} label={q.ask} value={typed} placeholder={q.hint} onChange={onType} />}
    </motion.fieldset>
  );
}
