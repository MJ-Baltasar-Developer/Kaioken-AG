import React from 'react';
import type { Verdict } from '../bridge';

export interface SecurityBadgeProps {
  verdict: Verdict;
}

const VERDICT_META: Record<Verdict, { label: string; className: string }> = {
  clean: { label: 'CLEAN', className: 'ag-badge ag-badge-ok' },
  caution: { label: 'CAUTION', className: 'ag-badge ag-badge-warn' },
  flagged: { label: 'FLAGGED', className: 'ag-badge ag-badge-warn' },
  critical: { label: 'CRITICAL', className: 'ag-badge ag-badge-danger' },
};

export function SecurityBadge({ verdict }: SecurityBadgeProps): React.ReactElement {
  const meta = VERDICT_META[verdict];
  return (
    <span className={meta.className} data-verdict={verdict}>
      <svg
        width="12"
        height="12"
        viewBox="0 0 16 16"
        fill="none"
        aria-hidden="true"
      >
        <path
          d="M8 1.5L13.5 3.5V7.8C13.5 11.1 11.1 13.7 8 14.7C4.9 13.7 2.5 11.1 2.5 7.8V3.5L8 1.5Z"
          stroke="currentColor"
          strokeWidth="1.5"
        />
      </svg>
      {meta.label}
    </span>
  );
}
