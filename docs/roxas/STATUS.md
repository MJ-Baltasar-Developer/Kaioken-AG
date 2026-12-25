# Status: Kaioken-AG, prompts for Antigravity and schoolwork

Updated: 2026-12-25
Phase: Sprint 1, the real app is built and waits for the user's first try
Branch: feat/student-web, from f16a520
Last evaluated commit: none

- [x] Chapter 1: Problem
- [x] Chapter 2: Related work
- [x] Chapter 3: Methodology
- [ ] Chapter 4: Results
- [ ] Chapter 5: Evaluation

## Now
The real app is in `apps/web` and works in a browser. It is online since 2026-12-25, by the user's decision and before the tests with other people: https://mj-baltasar-developer.github.io/Kaioken-AG/. The site is served from the `gh-pages` branch, which holds only the built page. To update it, build `apps/web` and push the new `dist/index.html` there. The older developer tools are unchanged, and their tests have not been run here because Rust is not installed.

## Next step
The user makes a prompt with the app and runs it in Antigravity. Fix what that shows, then review the code.

## Waiting on the user
- Try the app, also on a phone, and run one prompt in Antigravity.
- Find 5 testers of 18 and over who can use Antigravity, then 5 students for schoolwork.
- Choose an original public name before promoting the app.

## Later
- After the first release: Filipino and Taglish.
- Before offering it to schools: read the full DepEd Order 003, s. 2026.

## Lessons
1. Check that every answer changes the prompt in a useful way, because the first trial had two levels that added little.
2. Test several quick actions at once, because answers that arrived together overwrote each other.
