import React, { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { ChevronsLeftRight } from 'lucide-react';
import { clampSplit, splitKeyStep, splitValueText, type GfxState } from './gfx';

interface SplitHandleProps {
  /** Latest engine graphics state (frame rectangle and snapped divider, canvas CSS px). */
  state: GfxState | null;
  /** Requested split (fraction of the canvas width); used until the engine reports a divider. */
  split: number;
  /** Logical picture width (e.g. 320 or 426) for one-pixel keyboard steps; null when unknown. */
  logicalWidth: number | null;
  /** Touch controls are on screen: put the grip in the upper third, clear of the pads. */
  touchControls: boolean;
  /** New split fraction; `final` is true on release, keyboard and recentre. */
  onSplitChange: (split: number, final: boolean) => void;
  /** Gives keyboard focus back to the game canvas. */
  onFocusCanvas: () => void;
}

const DOUBLE_TAP_MS = 350;
const DOUBLE_TAP_PX = 12;

/**
 * Draggable grip for the EGA/HD split. Must be rendered as an absolutely positioned
 * child of the box the canvas fills, so its coordinates are canvas coordinates. The
 * engine draws the divider line itself; this only renders the grip and two labels.
 */
export const SplitHandle = React.memo(function SplitHandle({
  state,
  split,
  logicalWidth,
  touchControls,
  onSplitChange,
  onFocusCanvas,
}: SplitHandleProps) {
  const rootRef = useRef<HTMLDivElement>(null);
  const [box, setBox] = useState({ w: 0, h: 0 });
  /** Pointer x while dragging, or the released x until the engine reports a new divider. */
  const [dragX, setDragX] = useState<number | null>(null);
  const draggingRef = useRef<number | null>(null); // pointerId
  const heldStateRef = useRef<GfxState | null>(null); // state seen at release
  const pendingRef = useRef<number | null>(null);
  const rafRef = useRef<number | null>(null);
  const lastDownRef = useRef({ t: 0, x: 0, y: 0 });

  const onChangeRef = useRef(onSplitChange);
  useEffect(() => {
    onChangeRef.current = onSplitChange;
  });

  useLayoutEffect(() => {
    const el = rootRef.current;
    if (!el) return;
    const measure = () => setBox({ w: el.clientWidth, h: el.clientHeight });
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  useEffect(
    () => () => {
      if (rafRef.current !== null) cancelAnimationFrame(rafRef.current);
    },
    [],
  );

  // After a release, keep the grip where it was dropped until the engine reports
  // a newer state; then follow the engine's snapped divider again.
  useEffect(() => {
    if (draggingRef.current === null && heldStateRef.current !== state) {
      heldStateRef.current = null;
      setDragX(null);
    }
  }, [state]);

  // Picture rectangle intersected with the canvas.
  const frame = state?.frame ?? { x: 0, y: 0, w: box.w, h: box.h };
  const minX = Math.max(0, frame.x);
  const maxX = Math.max(minX, Math.min(box.w, frame.x + frame.w));
  const top = Math.max(0, frame.y);
  const bottom = Math.max(top, Math.min(box.h, frame.y + frame.h));
  const clampX = (x: number) => Math.min(maxX, Math.max(minX, x));

  const engineX = state ? state.dividerX : split * box.w;
  const x = dragX ?? clampX(engineX);
  const current = box.w > 0 ? clampSplit(x / box.w) : clampSplit(split);
  const gripY = touchControls ? top + (bottom - top) / 3 : (top + bottom) / 2;

  const flush = useCallback(() => {
    rafRef.current = null;
    if (pendingRef.current !== null) {
      onChangeRef.current(pendingRef.current, false);
      pendingRef.current = null;
    }
  }, []);

  /** One engine update per animation frame while dragging. */
  const sendThrottled = (value: number) => {
    pendingRef.current = value;
    if (rafRef.current === null) rafRef.current = requestAnimationFrame(flush);
  };

  const sendFinal = (value: number) => {
    if (rafRef.current !== null) cancelAnimationFrame(rafRef.current);
    rafRef.current = null;
    pendingRef.current = null;
    onChangeRef.current(clampSplit(value), true);
  };

  const pointerX = (clientX: number) => {
    const r = rootRef.current?.getBoundingClientRect();
    return r ? clampX(clientX - r.left) : x;
  };

  const onPointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    e.preventDefault(); // focus must stay on the canvas
    e.stopPropagation();
    if (draggingRef.current !== null || box.w <= 0) return;
    const now = performance.now();
    const last = lastDownRef.current;
    const isDouble =
      now - last.t < DOUBLE_TAP_MS &&
      Math.abs(e.clientX - last.x) < DOUBLE_TAP_PX &&
      Math.abs(e.clientY - last.y) < DOUBLE_TAP_PX;
    lastDownRef.current = isDouble ? { t: 0, x: 0, y: 0 } : { t: now, x: e.clientX, y: e.clientY };
    if (isDouble) {
      heldStateRef.current = state;
      setDragX(clampX(0.5 * box.w));
      sendFinal(0.5);
      return;
    }
    draggingRef.current = e.pointerId;
    e.currentTarget.setPointerCapture(e.pointerId);
    setDragX(pointerX(e.clientX));
  };

  const onPointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (draggingRef.current !== e.pointerId) return;
    const px = pointerX(e.clientX);
    setDragX(px);
    sendThrottled(px / box.w);
  };

  const endDrag = (e: React.PointerEvent<HTMLDivElement>) => {
    if (draggingRef.current !== e.pointerId) return;
    draggingRef.current = null;
    if (e.currentTarget.hasPointerCapture(e.pointerId)) {
      e.currentTarget.releasePointerCapture(e.pointerId);
    }
    const px = e.type === 'pointercancel' ? (dragX ?? x) : pointerX(e.clientX);
    heldStateRef.current = state;
    setDragX(px);
    sendFinal(px / box.w);
    onFocusCanvas();
  };

  const onKeyDown = (e: React.KeyboardEvent<HTMLDivElement>) => {
    const step = splitKeyStep(frame.w, box.w, logicalWidth) * (e.shiftKey ? 10 : 1);
    const lo = box.w > 0 ? minX / box.w : 0;
    const hi = box.w > 0 ? maxX / box.w : 1;
    let next: number | null = null;
    switch (e.key) {
      case 'ArrowLeft':
      case 'ArrowDown':
        next = current - step;
        break;
      case 'ArrowRight':
      case 'ArrowUp':
        next = current + step;
        break;
      case 'Home':
        next = lo;
        break;
      case 'End':
        next = hi;
        break;
      case 'Enter':
      case 'Escape':
        e.preventDefault();
        e.stopPropagation();
        onFocusCanvas();
        return;
      default:
        return;
    }
    e.preventDefault();
    e.stopPropagation();
    const v = Math.min(hi, Math.max(lo, next));
    heldStateRef.current = state;
    setDragX(v * box.w);
    sendFinal(v);
  };

  return (
    <div
      ref={rootRef}
      className="absolute inset-0 pointer-events-none z-10"
      aria-hidden={box.w <= 0 ? true : undefined}
    >
      {box.w > 0 && (
        <div className="absolute" style={{ left: x, top: gripY, width: 0, height: 0 }}>
          <span
            aria-hidden="true"
            className="absolute right-7 -translate-y-1/2 px-1.5 py-0.5 rounded bg-black/60 text-[10px] font-mono font-semibold tracking-wider text-slate-200 pointer-events-none select-none"
          >
            EGA
          </span>
          <span
            aria-hidden="true"
            className="absolute left-7 -translate-y-1/2 px-1.5 py-0.5 rounded bg-black/60 text-[10px] font-mono font-semibold tracking-wider text-[#55FFFF] pointer-events-none select-none"
          >
            HD
          </span>
          <div
            role="slider"
            tabIndex={0}
            aria-label="EGA / HD split"
            aria-orientation="horizontal"
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={Math.round(current * 100)}
            aria-valuetext={splitValueText(current)}
            title="Drag to move the split; double-click to centre"
            onPointerDown={onPointerDown}
            onPointerMove={onPointerMove}
            onPointerUp={endDrag}
            onPointerCancel={endDrag}
            onMouseDown={(e) => e.preventDefault()}
            onKeyDown={onKeyDown}
            className="group absolute -translate-x-1/2 -translate-y-1/2 w-11 h-11 flex items-center justify-center rounded-full pointer-events-auto touch-none select-none cursor-ew-resize outline-none"
          >
            <span className="w-6 h-6 rounded-full border-2 border-white/85 bg-black/55 shadow-[0_0_10px_rgba(0,0,0,0.8)] flex items-center justify-center text-white group-focus-visible:ring-2 group-focus-visible:ring-[#55FFFF]">
              <ChevronsLeftRight className="w-3.5 h-3.5" />
            </span>
          </div>
        </div>
      )}
    </div>
  );
});
