import { useLayoutEffect, useRef } from 'react';

interface Props { id: string; label?: string; value: string; placeholder: string; onChange: (text: string) => void; className?: string; rows?: number }

/** A text box that grows with its text, so nothing is ever cut off. */
export function GrowingBox({ id, label, value, placeholder, onChange, className = 'box', rows = 1 }: Props) {
  const ref = useRef<HTMLTextAreaElement>(null);
  useLayoutEffect(() => {
    const fit = () => {
      const box = ref.current;
      if (!box) return;
      box.style.height = 'auto';
      box.style.height = `${box.scrollHeight + box.offsetHeight - box.clientHeight}px`;
    };
    fit();
    addEventListener('resize', fit);
    void document.fonts?.ready.then(fit);
    return () => removeEventListener('resize', fit);
  }, [value, placeholder]);
  return <textarea ref={ref} id={id} className={className} rows={rows} aria-label={label} value={value} placeholder={placeholder} onChange={(e) => onChange(e.target.value)} />;
}
