import React, { useEffect, useRef } from 'react';
import { ArrowDown, ArrowLeft, ArrowRight, ArrowUp } from 'lucide-react';

interface TouchControlsProps {
  visible: boolean;
  onMaskChange: (bit: number, pressed: boolean) => void;
}

const TouchBtn: React.FC<{
  label: React.ReactNode;
  bit: number;
  className?: string;
  onMaskChange: (bit: number, pressed: boolean) => void;
}> = ({ label, bit, className = '', onMaskChange }) => {
  // Only send a release for a button that is actually held.
  const heldRef = useRef(false);
  const release = () => {
    if (!heldRef.current) return;
    heldRef.current = false;
    onMaskChange(bit, false);
  };
  // A button that unmounts while held (overlay hidden) must not leave its bit stuck.
  const onMaskChangeRef = useRef(onMaskChange);
  useEffect(() => {
    onMaskChangeRef.current = onMaskChange;
  });
  useEffect(
    () => () => {
      if (heldRef.current) onMaskChangeRef.current(bit, false);
    },
    [bit],
  );
  return (
    <button
      type="button"
      tabIndex={-1}
      onPointerDown={(e) => {
        e.preventDefault();
        if (heldRef.current) return;
        heldRef.current = true;
        onMaskChange(bit, true);
      }}
      onPointerUp={release}
      onPointerCancel={release}
      onPointerLeave={release}
      className={`select-none touch-none rounded-xl border border-white/20 bg-black/55 backdrop-blur-md active:bg-[#55FFFF]/35 active:border-[#55FFFF] text-white flex items-center justify-center shadow-lg ${className}`}
    >
      {label}
    </button>
  );
};

export const TouchControls: React.FC<TouchControlsProps> = ({ visible, onMaskChange }) => {
  if (!visible) return null;

  return (
    <div className="fixed inset-x-0 bottom-4 z-20 px-4 flex items-end justify-between pointer-events-none">
      {/* D-Pad */}
      <div className="grid grid-cols-3 gap-1.5 w-36 h-36 pointer-events-auto">
        <div />
        <TouchBtn bit={2} label={<ArrowUp className="w-5 h-5" />} onMaskChange={onMaskChange} />
        <div />
        <TouchBtn bit={0} label={<ArrowLeft className="w-5 h-5" />} onMaskChange={onMaskChange} />
        <div />
        <TouchBtn bit={1} label={<ArrowRight className="w-5 h-5" />} onMaskChange={onMaskChange} />
        <div />
        <TouchBtn bit={3} label={<ArrowDown className="w-5 h-5" />} onMaskChange={onMaskChange} />
        <div />
      </div>

      {/* Action Buttons */}
      <div className="flex items-center gap-2.5 pointer-events-auto">
        <TouchBtn
          bit={6}
          label={<span className="font-mono text-xs font-bold text-[#FFFF55]">RAY</span>}
          className="w-14 h-14"
          onMaskChange={onMaskChange}
        />
        <TouchBtn
          bit={5}
          label={<span className="font-mono text-xs font-bold text-[#FF55FF]">POGO</span>}
          className="w-14 h-14"
          onMaskChange={onMaskChange}
        />
        <TouchBtn
          bit={4}
          label={<span className="font-mono text-xs font-bold text-[#55FFFF]">JUMP</span>}
          className="w-16 h-16"
          onMaskChange={onMaskChange}
        />
      </div>
    </div>
  );
};
