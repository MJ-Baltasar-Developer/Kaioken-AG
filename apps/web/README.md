# Kaioken-AG web app

Turns a rough idea into a strong prompt for Google Antigravity, or for schoolwork in any chatbot. It uses no AI, account or server.

| Goal | Command, from this folder |
| --- | --- |
| Install, once | `npm install` in the repository root |
| Work on it | `npm run dev`, then open http://localhost:5180 |
| Test | `npm test` |
| Build | `npm run build`, then double-click `dist/index.html` |

- `src/modes.ts` holds every question and every sentence the app can add. Change wording here.
- `src/domain/` holds the rules, with their tests.
- `src/components/` holds the screen parts. Ember is the flame, and Sparks is the paper that flies up.
