# Chapter 1: Problem

> **Changed on 2026-12-25:** the user chose Antigravity first, with schoolwork as a second option. The first approved version covered schoolwork only.

## Background
Kaioken-AG was built to turn a rough idea into a strong prompt for a coding agent. On 2026-12-25 the main code was read, but not run. The prompt compiler places the user's sentence, unchanged, under generic rules (`crates/ag-prompt/src/compiler.rs:38`), and the "Polish with AI" switch is not connected to anything. The app also needs a desktop install and assumes a developer.

The AG in the name stands for Antigravity, Google's coding tool. The user wants to keep that purpose, make it easy for students and beginners on free plans, and offer schoolwork as a second option. This is a new, separate web app in the same repository.

## The problem
**In Antigravity,** a beginner types "make a login page". It does not know what the project uses, what "done" means, or what to leave alone, so it guesses. A wrong guess costs part of a weekly free limit and can change working code.

**In schoolwork,** a student types "help me with my essay about climate change". The chatbot does not know their level, what the teacher asked for, or what they have done so far, so it guesses. The answer is generic, or it does the homework for them.

- **Missing details.** Only the student knows them, and nothing asks.
- **Answers instead of learning.** A plain chatbot can raise practice scores and still lower exam scores (Chapter 2).
- **Barriers.** Installs, accounts, API keys and paid plans shut many students out.

## Who it is for
1. **Main:** students and beginners of 18 and over who build things with Antigravity on its free plan. Antigravity does not accept younger users.
2. **Second:** students of 13 and over who use a chatbot for schoolwork, mostly on a phone.

## Goals and how we measure them
| Goal | Measure | Target |
| --- | --- | --- |
| Better results in Antigravity | 5 people of 18 and over bring 2 small tasks each. For each, they compare the result of their own prompt with the result of the powered-up one, without knowing which is which. | Powered-up preferred in at least 8 of 10 |
| Better schoolwork answers | The same comparison with 5 students | At least 8 of 10 |
| Quick | Time from opening the page to copying a prompt, first use, no help | 60 seconds or less for 4 of 5 students |
| Helps learning | Read all 10 powered-up schoolwork answers | None hands over finished homework unless the student chose that |
| Private | Watch network traffic while using every screen | Nothing the student types is sent |
| Works on a phone | Every screen at 360 pixels wide, with keyboard and screen reader checks | No blocked step |
| Free | Running cost | Zero, apart from an optional web address |

Ten comparisons are a go or no-go check, not proof. The Antigravity result decides if the project goes on. The schoolwork result decides only if that option stays.

## Scope
1. A web page that opens without an install, account or API key.
2. Antigravity, shown first: **Build or add something** and **Fix a problem**. Schoolwork: **Explain it to me** and **Check my draft**. More modes only if testers ask for them.
3. Three short questions per mode, or five when building something. Every question can be skipped.
4. Always full power, called **x10**: it adds the answers and starts with a plan in Antigravity, or with coaching in schoolwork. One option skips that step for tiny jobs.
5. Before and after side by side, with one short reason for each addition.
6. Copy, then paste into Antigravity or a chatbot.
7. A warning when the text seems to hold personal details or a password.
8. A short "How I used AI" note that students can copy into their work.

## Out of scope
- Calling an AI from our side, accounts, saved history across devices, ads and tracking
- Detecting AI writing, or helping to hide it
- The skills explorer, desktop app, VS Code extension and Rust core. They stay in the repository, unchanged.
- Children under 13, and Antigravity for anyone under 18
- Reading the user's project files. Antigravity already does that.
- Filipino and Taglish in the first release. The text is kept in one place so they can follow.

## Assumptions
- Students will answer two or three questions if they are quick to tap. Not tested.
- The first users are students in the Philippines. Confirmed by the user on 2026-12-25.
- Schoolwork users mostly use a phone, and Antigravity users a computer. Not measured.
- Five testers can be found.
