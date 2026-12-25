import { expect, it } from 'vitest';
import { privacyCheck } from './privacyCheck';

it.each([
  ['mail me at ana.cruz@example.com', 'an email address'],
  ['text 0917 123 4567 pls', 'a phone number'],
  ['+63 917-123-4567', 'a phone number'],
  ['key is AIzaSyA1234567890abcdefghijklmnopqrstuv', 'a password or key'],
  ['OPENAI_API_KEY=sk-proj-abcdefghijklmnop1234', 'a password or key'],
  ['password: hunter22', 'a password or key'],
  ['Bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.abc123def456', 'a password or key'],
])('notices %s', (text, found) => expect(privacyCheck(text)).toContain(found));

it.each([
  'make a login page with a password field and an API key setting',
  'The war lasted from 1939 to 1945 and cost 1,234,567,890 dollars',
  'solve 3.14159265358979 x 12 and 2026-12-25',
  'wrong password: show a message',
  'error at @src/login.js line 120',
])('stays quiet for %s', (text) => expect(privacyCheck(text)).toEqual([]));
