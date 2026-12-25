import { useEffect, useRef } from 'react';

export type Mood = 'asleep' | 'awake' | 'fired' | 'cheer';
const MOUTH: Record<Mood, string> = { asleep: 'M55 108h10', awake: 'M52 105q8 7 16 0', fired: 'M50 103q10 12 20 0Z', cheer: 'M48 101q12 18 24 0Z' };

/** Ember, the little flame that shows how strong the prompt is. Decoration only: the same facts are always in text too. */
export function Ember({ mood, small }: { mood: Mood; small?: boolean }) {
  const ref = useRef<SVGSVGElement>(null);
  useEffect(() => {
    if (small || !matchMedia('(pointer: fine) and (prefers-reduced-motion: no-preference)').matches) return;
    const look = (e: PointerEvent) => {
      const box = ref.current?.getBoundingClientRect();
      if (!box) return;
      const x = e.clientX - box.left - box.width / 2;
      const y = e.clientY - box.top - box.height / 2;
      const far = Math.hypot(x, y) || 1;
      const reach = Math.min(1, far / 200) * 4;
      ref.current?.style.setProperty('--look', `translate(${((x / far) * reach).toFixed(1)}px, ${((y / far) * reach).toFixed(1)}px)`);
    };
    addEventListener('pointermove', look, { passive: true });
    return () => removeEventListener('pointermove', look);
  }, [small]);
  return (
    <svg ref={ref} className={`ember ${mood}${small ? ' small' : ''}`} viewBox="0 0 120 140" aria-hidden="true">
      <g className="ember-body">
        <path className="ember-side" d="M8 66c-9-8-6-18-1-26 2 7 9 10 10 18 1 6-4 11-9 8Z" />
        <path className="ember-side right" d="M108 52c-8-9-3-18 3-25 1 7 8 11 8 18 0 7-6 11-11 7Z" />
        <path className="ember-outer" d="M62 6c8 30 44 42 44 82 0 28-20 46-46 46S14 116 14 88c0-26 24-34 28-58 8 6 12 12 13 20C60 38 63 24 62 6Z" />
        <path className="ember-inner" d="M62 58c5 14 27 20 27 42 0 17-13 26-29 26s-29-9-29-26c0-14 12-18 16-30 5 3 7 6 8 10 4-6 7-13 7-22Z" />
        {mood === 'asleep' || mood === 'cheer' ? (
          <path className="ember-line" d={mood === 'asleep' ? 'M39 93q6 5 12 0M69 93q6 5 12 0' : 'M38 93q7-11 14 0M68 93q7-11 14 0'} />
        ) : (
          <g className="ember-eyes">
            <g className="ember-look">
              <ellipse cx="45" cy="91" rx="5.5" ry="7.5" />
              <ellipse cx="75" cy="91" rx="5.5" ry="7.5" />
              <circle className="ember-glint" cx="47" cy="88" r="2" />
              <circle className="ember-glint" cx="77" cy="88" r="2" />
            </g>
          </g>
        )}
        <path className={MOUTH[mood].endsWith('Z') ? 'ember-mouth' : 'ember-line'} d={MOUTH[mood]} />
      </g>
    </svg>
  );
}
