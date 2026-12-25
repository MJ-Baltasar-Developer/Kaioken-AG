import { useEffect, useRef, useState } from 'react';
import { AnimatePresence, MotionConfig, motion, useAnimate, useReducedMotion } from 'motion/react';
import { Ember, type Mood } from './components/Ember';
import { GrowingBox } from './components/GrowingBox';
import { NextSteps } from './components/NextSteps';
import { QuestionField } from './components/QuestionField';
import { Sheet } from './components/Sheet';
import { Sparks, type SparksHandle } from './components/Sparks';
import { copyText } from './copyText';
import { activeQuestions, answerText, buildPrompt, emptyDraft, power, promptText, type Draft } from './domain/buildPrompt';
import { privacyCheck } from './domain/privacyCheck';
import { GROUPS, MODES, modesIn, type GroupId } from './modes';
import { useDrafts, type Change } from './useDrafts';

const list = (items: string[]) => (items.length > 1 ? `${items.slice(0, -1).join(', ')} and ${items.at(-1)}` : items[0]);

export function App() {
  const { draft, setMode, update } = useDrafts();
  const [copied, setCopied] = useState<'no' | 'yes' | 'blocked'>('no');
  const [open, setOpen] = useState<string | null>(null);
  const [cleared, setCleared] = useState<Draft | null>(null);
  const [stageInView, setStageInView] = useState(true);
  const [sheet, animateSheet] = useAnimate<HTMLDivElement>();
  const stage = useRef<HTMLElement>(null);
  const sparks = useRef<SparksHandle>(null);
  const typing = useRef(0);
  const example = useRef(0);
  const calm = useReducedMotion();

  const mode = MODES[draft.mode];
  const group = GROUPS[mode.group];
  const questions = activeQuestions(draft);
  const answered = questions.filter((q) => answerText(q, draft)).length;
  const ready = draft.idea.trim() !== '';
  const heat = power(draft);
  const parts = buildPrompt(draft);
  const why = parts.find((p) => p.id === open)?.why;
  const found = privacyCheck(promptText(parts));
  const mood: Mood = copied === 'yes' ? 'cheer' : !ready ? 'asleep' : heat === 1 ? 'fired' : 'awake';

  // A little burst whenever the prompt gets stronger.
  const before = useRef({ heat, mode: draft.mode });
  useEffect(() => {
    if (before.current.mode === draft.mode && heat > before.current.heat) sparks.current?.burst(heat === 1 ? 44 : 16);
    before.current = { heat, mode: draft.mode };
  }, [heat, draft.mode]);

  useEffect(() => {
    if (!stage.current || !('IntersectionObserver' in window)) return;
    const watch = new IntersectionObserver(([e]) => setStageInView(e!.isIntersecting), { rootMargin: '0px 0px -120px' });
    watch.observe(stage.current);
    return () => watch.disconnect();
  }, []);
  useEffect(() => () => clearInterval(typing.current), []);

  const change = (next: Change) => {
    clearInterval(typing.current);
    setCopied('no');
    setCleared(null);
    update(next);
  };
  const go = (id: typeof draft.mode) => {
    clearInterval(typing.current);
    setCopied('no');
    setCleared(null);
    setOpen(null);
    setMode(id);
  };
  const showExample = () => {
    const text = mode.examples[example.current++ % mode.examples.length]!;
    if (calm) return change({ idea: text });
    change({ idea: '' });
    let at = 0;
    typing.current = window.setInterval(() => {
      update({ idea: text.slice(0, ++at) });
      if (at >= text.length) clearInterval(typing.current);
    }, 24);
  };
  const startOver = () => {
    const old = draft;
    change(emptyDraft(draft.mode));
    setCleared(old);
    document.getElementById('idea')?.focus();
  };
  const copy = async () => {
    const ok = await copyText(promptText(parts));
    setCopied(ok ? 'yes' : 'blocked');
    if (!ok) {
      const lines = sheet.current?.querySelector('.lines');
      if (lines) getSelection()?.selectAllChildren(lines);
      return;
    }
    navigator.vibrate?.(12);
    if (calm) return;
    sparks.current?.burst(90);
    animateSheet(sheet.current, { y: [0, 10, -34, 0], rotate: [0, 0.6, -1.2, 0] }, { duration: 0.75, times: [0, 0.16, 0.5, 1], ease: 'easeOut' });
  };

  return (
    <MotionConfig reducedMotion="user">
      <div className="app" data-heat={Math.round(heat * 4)}>
        <main className="desk">
          <header>
            <p className="brand"><Ember mood="awake" small />Kaioken-AG</p>
            <div className="switch" role="group" aria-label="What is it for?">
              {(Object.keys(GROUPS) as GroupId[]).map((id) => (
                <button key={id} type="button" aria-pressed={mode.group === id} onClick={() => mode.group !== id && go(modesIn(id)[0]!)}>
                  {mode.group === id && <motion.span layoutId="switch" className="pill" transition={{ type: 'spring', stiffness: 500, damping: 36 }} />}
                  <span>{GROUPS[id].name}</span>
                </button>
              ))}
            </div>
          </header>

          <p className="intro">{group.intro}</p>
          <div className="modes" role="group" aria-label="What do you need?">
            {modesIn(mode.group).map((id) => (
              <button key={id} type="button" aria-pressed={draft.mode === id} onClick={() => go(id)}>
                {MODES[id].name}
                {draft.mode === id && <motion.span layoutId="mode" className="underline" transition={{ type: 'spring', stiffness: 500, damping: 36 }} />}
              </button>
            ))}
          </div>

          <h1><label htmlFor="idea">{mode.ask}</label></h1>
          <GrowingBox id="idea" className="idea" rows={2} value={draft.idea} placeholder={mode.hint} onChange={(idea) => change({ idea })} />
          <div className="tools">
            <button type="button" className="link" onClick={showExample}>Show me an example</button>
            {cleared ? (
              <button type="button" className="link" onClick={() => change(cleared)}>Undo start over</button>
            ) : (
              (ready || answered > 0 || draft.work !== '') && <button type="button" className="link" onClick={startOver}>Start over</button>
            )}
          </div>

          {mode.takesWork && (
            <div className="work">
              <label htmlFor="work">Your draft</label>
              <p className="tip">Paste it here, or leave this empty and paste it in the chatbot.</p>
              <GrowingBox id="work" value={draft.work} placeholder="Paste your draft" rows={3} onChange={(work) => change({ work })} />
            </div>
          )}

          <section aria-labelledby="quick-title">
            <div className="questions-head">
              <h2 id="quick-title">Quick questions</h2>
              <p>{answered} of {questions.length} answered. Skip any you like.</p>
            </div>
            <AnimatePresence initial={false} mode="popLayout">
              {questions.map((q) => (
                <QuestionField
                  key={`${draft.mode}-${q.id}`}
                  question={q}
                  picked={draft.picks[q.id] ?? []}
                  typed={draft.texts[q.id] ?? ''}
                  answered={answerText(q, draft) !== ''}
                  onPick={(label) =>
                    change(({ picks }) => {
                      const had = picks[q.id] ?? [];
                      return { picks: { ...picks, [q.id]: had.includes(label) ? had.filter((x) => x !== label) : q.single ? [label] : [...had, label] } };
                    })
                  }
                  onType={(text) => change(({ texts }) => ({ texts: { ...texts, [q.id]: text } }))}
                />
              ))}
            </AnimatePresence>
          </section>
          <footer>What you type stays in this tab. It is not sent to us or to any AI. {group.note}</footer>
        </main>

        <aside className="stage" ref={stage} aria-label="Your prompt">
          <Sparks ref={sparks} />
          <div className="launch">
            <div className="lift" ref={sheet}>
              <Ember mood={mood} />
              <div className="sheet">
                {ready ? <Sheet parts={parts} open={open} onOpen={setOpen} /> : <p className="empty">Your prompt gets built here. Start with your idea.</p>}
              </div>
            </div>
            <span className="shadow" aria-hidden="true" />
          </div>

          <div className="controls">
            <AnimatePresence mode="wait" initial={false}>
              {copied === 'yes' ? (
                <NextSteps key="next" draft={draft} />
              ) : (
                <motion.div key="why" className="why" id="why" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0, transition: { duration: 0.1 } }}>
                  {ready && <p>{why ?? 'Tap a highlight to see why it helps.'}</p>}
                  <label className="skip">
                    <input type="checkbox" checked={draft.quick} onChange={(e) => change({ quick: e.target.checked })} />
                    <span className="track" aria-hidden="true" />
                    {group.skip}
                  </label>
                </motion.div>
              )}
            </AnimatePresence>
            {ready && found.length > 0 && <p className="warning" role="status">This looks like it has {list(found)}. Take it out unless you really need it.</p>}
            <button type="button" className="copy" disabled={!ready} onClick={copy}>{copied === 'yes' ? 'Copied' : 'Copy my prompt'}</button>
            <p className="care" role="status">
              {copied === 'yes' ? 'Your prompt is copied.' : copied === 'blocked' ? 'This browser blocked copying. Your prompt is selected, so copy it by hand.' : group.care}
            </p>
          </div>
        </aside>

        <AnimatePresence>
          {ready && !stageInView && (
            <motion.div className="bar" initial={{ y: 90 }} animate={{ y: 0 }} exit={{ y: 90 }} transition={{ type: 'spring', stiffness: 420, damping: 36 }}>
              <Ember mood={mood} small />
              <span>{answered} of {questions.length} answered</span>
              <button type="button" onClick={() => stage.current?.scrollIntoView({ behavior: calm ? 'auto' : 'smooth' })}>See my prompt</button>
            </motion.div>
          )}
        </AnimatePresence>
      </div>
    </MotionConfig>
  );
}
