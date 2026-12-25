import { AnimatePresence, motion } from 'motion/react';
import type { Part } from '../domain/buildPrompt';

interface Props { parts: Part[]; open: string | null; onOpen: (id: string | null) => void }

/** The prompt on ruled paper. The person's words are plain ink, and everything added is highlighted. */
export function Sheet({ parts, open, onOpen }: Props) {
  const rows = parts.reduce<Part[][]>((all, p) => (p.inline && all.length ? [...all.slice(0, -1), [...all[all.length - 1]!, p]] : [...all, [p]]), []);
  return (
    <div className="lines">
      <AnimatePresence initial={false}>
        {rows.map((row) => (
          <motion.div
            key={row[row.length - 1]!.id}
            className="line"
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: 'auto', opacity: 1 }}
            exit={{ height: 0, opacity: 0, transition: { duration: 0.16 } }}
            transition={{ type: 'spring', stiffness: 380, damping: 34 }}
          >
            {row.map((p, i) => (
              <span key={p.id}>
                {i > 0 && ' '}
                {p.kind === 'own' ? (
                  p.text
                ) : (
                  <span
                    role="button"
                    tabIndex={0}
                    className={`mark ${p.kind}`}
                    aria-expanded={open === p.id}
                    aria-controls="why"
                    onClick={() => onOpen(open === p.id ? null : p.id)}
                    onKeyDown={(e) => {
                      if (e.key !== 'Enter' && e.key !== ' ') return;
                      e.preventDefault();
                      onOpen(open === p.id ? null : p.id);
                    }}
                  >
                    {p.text}
                  </span>
                )}
              </span>
            ))}
          </motion.div>
        ))}
      </AnimatePresence>
    </div>
  );
}
