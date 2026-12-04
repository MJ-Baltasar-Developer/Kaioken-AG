export type BudgetSeverity = 'ok' | 'warning' | 'critical';

export interface StatusBarViewModel {
  text: string;
  tooltip: string;
  severity: BudgetSeverity;
  evictionRisk: boolean;
}

export const ANTIGRAVITY_TOKEN_CEILING = 20_000;

export function formatBudgetStatusBar(
  usedTokens: number,
  ceilingTokens: number = ANTIGRAVITY_TOKEN_CEILING,
): StatusBarViewModel {
  const safeUsed = Math.max(0, Math.round(usedTokens));
  const safeCeiling = Math.max(1, Math.round(ceilingTokens));
  const ratio = safeUsed / safeCeiling;
  const evictionRisk = safeUsed > safeCeiling;

  let severity: BudgetSeverity = 'ok';
  if (evictionRisk) {
    severity = 'critical';
  } else if (ratio >= 0.85) {
    severity = 'warning';
  }

  const formattedUsed = safeUsed.toLocaleString('en-US');
  const formattedCeiling = safeCeiling.toLocaleString('en-US');
  const remaining = safeCeiling - safeUsed;

  const text = `AG Budget: ${formattedUsed} / ${formattedCeiling} tok`;
  const tooltip = evictionRisk
    ? `EVICTION RISK: Antigravity customization budget exceeded by ${Math.abs(remaining).toLocaleString('en-US')} tokens.`
    : `Antigravity customization budget (${Math.round(ratio * 100)}% used, ${remaining.toLocaleString('en-US')} tokens remaining).`;

  return { text, tooltip, severity, evictionRisk };
}
