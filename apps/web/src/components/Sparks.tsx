import { useEffect, useImperativeHandle, useRef, type Ref } from 'react';

export interface SparksHandle { burst: (count: number) => void }
interface Spark { x: number; y: number; vx: number; vy: number; size: number; spin: number; turn: number; life: number; color: string }
const COLORS = ['#ffffff', '#ffe14d', '#1c1220', '#ff9ec4'];

/** Paper bits that fall upward. Draws only while some are in the air, so it costs nothing at rest. */
export function Sparks({ ref }: { ref: Ref<SparksHandle> }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const sparks = useRef<Spark[]>([]);
  const frame = useRef(0);
  useEffect(() => () => cancelAnimationFrame(frame.current), []);
  useImperativeHandle(ref, () => ({
    burst(count) {
      const c = canvas.current;
      if (!c || matchMedia('(prefers-reduced-motion: reduce)').matches) return;
      const ctx = c.getContext('2d');
      if (!ctx) return;
      const { width, height } = c.getBoundingClientRect();
      const scale = Math.min(devicePixelRatio, 2);
      c.width = width * scale;
      c.height = height * scale;
      for (let i = 0; i < count; i++) {
        sparks.current.push({
          x: width / 2 + (Math.random() - 0.5) * Math.min(width, 560),
          y: height * (0.55 + Math.random() * 0.3),
          vx: (Math.random() - 0.5) * 190,
          vy: -80 - Math.random() * 170,
          size: 5 + Math.random() * 9,
          spin: (Math.random() - 0.5) * 9,
          turn: Math.random() * 6,
          life: 1,
          color: COLORS[i % COLORS.length]!,
        });
      }
      sparks.current = sparks.current.slice(-160);
      cancelAnimationFrame(frame.current);
      let last = performance.now();
      const draw = (now: number) => {
        const dt = Math.min((now - last) / 1000, 0.05);
        last = now;
        ctx.setTransform(scale, 0, 0, scale, 0, 0);
        ctx.clearRect(0, 0, width, height);
        sparks.current = sparks.current.filter((s) => (s.life -= dt * 0.62) > 0);
        for (const s of sparks.current) {
          s.vy -= 260 * dt;
          s.vx *= 1 - dt;
          s.x += s.vx * dt;
          s.y += s.vy * dt;
          s.turn += s.spin * dt;
          ctx.save();
          ctx.globalAlpha = Math.min(1, s.life * 2);
          ctx.translate(s.x, s.y);
          ctx.rotate(s.turn);
          ctx.scale(1, Math.cos(s.turn * 1.7));
          ctx.fillStyle = s.color;
          ctx.fillRect(-s.size / 2, -s.size / 3, s.size, s.size / 1.5);
          ctx.restore();
        }
        if (sparks.current.length) frame.current = requestAnimationFrame(draw);
        else ctx.clearRect(0, 0, width, height);
      };
      frame.current = requestAnimationFrame(draw);
    },
  }));
  return <canvas ref={canvas} className="sparks" aria-hidden="true" />;
}
