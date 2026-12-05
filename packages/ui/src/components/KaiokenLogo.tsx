import React from 'react';

export interface KaiokenLogoProps {
  size?: number;
  className?: string;
}

/** Kaioken-AG official brand mark (Option C: Kaioken Wing). */
export function KaiokenLogo({
  size = 38,
  className = '',
}: KaiokenLogoProps): React.ReactElement {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 128 128"
      width={size}
      height={size}
      fill="none"
      className={`ag-brand-logo ${className}`.trim()}
      aria-hidden="true"
    >
      <defs>
        <linearGradient
          id="ag-kaioken-wing-bg"
          x1="16"
          y1="12"
          x2="112"
          y2="116"
          gradientUnits="userSpaceOnUse"
        >
          <stop offset="0%" stopColor="#F97316" />
          <stop offset="52%" stopColor="#EC4899" />
          <stop offset="100%" stopColor="#6366F1" />
        </linearGradient>
      </defs>
      <rect x="8" y="8" width="112" height="112" rx="28" fill="url(#ag-kaioken-wing-bg)" />
      <rect
        x="11"
        y="11"
        width="106"
        height="106"
        rx="25"
        stroke="#FFFFFF"
        strokeOpacity="0.24"
        strokeWidth="2"
      />
      <path d="M34 86L64 32L94 86H78L64 60L50 86H34Z" fill="#FFFFFF" />
      <path d="M46 96L64 66L82 96H69L64 87L59 96H46Z" fill="#FFFFFF" fillOpacity="0.78" />
    </svg>
  );
}
