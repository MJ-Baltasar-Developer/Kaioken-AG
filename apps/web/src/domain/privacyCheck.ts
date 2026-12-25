export type Finding = 'an email address' | 'a phone number' | 'a password or key';

const RULES: [Finding, RegExp][] = [
  ['an email address', /[\w.+-]+@[\w-]+\.[a-z]{2,}/i],
  // Philippine mobile numbers, and international numbers that start with +.
  ['a phone number', /(?<![\d.,])(?:\+\d{1,3}[ -]?(?:\d[ -]?){8,11}\d|09\d{2}[ -]?\d{3}[ -]?\d{4})(?!\d)/],
  // Known key shapes, then "password: value" where the value looks like a secret and not like a word.
  ['a password or key', /\b(?:sk-[\w-]{16,}|AIza[\w-]{20,}|gh[pousr]_\w{20,}|AKIA[A-Z0-9]{12,}|eyJ[\w-]{8,}\.[\w-]{8,}\.[\w-]{6,})|-----BEGIN [A-Z ]*PRIVATE KEY/],
  ['a password or key', /(?:password|passwd|pwd|secret|token|api[ _-]?key)["']?\s*[:=]\s*["']?(?=\S*\d)(?=\S*[a-z])\S{6,}/i],
];

/** Lists what looks private. It can miss things, so never tell people their text is safe. */
export const privacyCheck = (text: string): Finding[] => [...new Set(RULES.filter(([, rule]) => rule.test(text)).map(([found]) => found))];
