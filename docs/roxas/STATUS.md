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
The real app is in `apps/web` and works in a browser. Nothing is committed or published. The older developer tools are unchanged, and their tests have not been run here because Rust is not installed.

## Next step
The user makes a prompt with the app and runs it in Antigravity. Fix what that shows, then review the code.

## Waiting on the user
- Try the app, also on a phone, and run one prompt in Antigravity.
- Before the public release: find 5 testers of 18 and over who can use Antigravity, then 5 students for schoolwork.
- Before release: choose a public name.

## Later
- After the first release: Filipino and Taglish.
- Before offering it to schools: read the full DepEd Order 003, s. 2026.

## Lessons
1. Check that every answer changes the prompt in a useful way, because the first trial had two levels that added little.
2. Test several quick actions at once, because answers that arrived together overwrote each other.
