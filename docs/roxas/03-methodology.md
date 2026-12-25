# Chapter 3: Methodology

> **Changed on 2026-12-25:** the user chose Antigravity first, with schoolwork as a second option. The first approved version covered schoolwork only.

## Approach
Test the idea before building the app. A clickable trial with all four modes goes to testers first, Antigravity before schoolwork. The real app, the final look and the release follow only if the Antigravity trial meets the target in Chapter 1.

Work happens on the branch `feat/student-web`.

> **Changed on 2026-12-25, by the user:** build the real app now, before the tests with other people. The user's own project in Antigravity is the first real test. Task 02 still happens before the public release.

## Stack and why
| Choice | Why |
| --- | --- |
| React 19, TypeScript, Vite | Already used in this repository |
| New folder `apps/web` | Keeps the developer tools untouched. The npm workspace already includes `apps/*`. |
| Plain CSS with its own look | The shared `packages/ui` is made for developers and looks generic |
| Motion | Lines and questions that move in and out smoothly |
| Vitest and Testing Library | Rules and screens. Sizes and network requests are checked in a real browser with a script, not with Playwright. |
| One HTML file with everything inside | Opens with a double-click, and needs nothing from other servers |
| GitHub Pages | Free for a public repository, and serves plain files |

No server, database, AI service or analytics. Rust is not needed.

## Architecture
The person picks a mode, types an idea, answers the questions, and copies the result.

| Part | Job |
| --- | --- |
| `src/modes.ts` | All modes: questions, tap answers, wording and reasons |
| `src/domain/buildPrompt.ts` | Turns mode, idea and answers into a prompt and a list of additions. No screen code. The same input always gives the same result. |
| `src/domain/privacyCheck.ts` | Finds likely emails, phone numbers and passwords or keys |
| `src/domain/aiNote.ts` | Writes the "How I used AI" note |
| `src/components/` | Questions, the paper with the prompt, next steps, Ember the flame, and the flying paper |
| `src/useDrafts.ts` | Keeps one draft for each mode in this tab |

### What the prompt contains
> **Changed on 2026-12-25, after the user's first try:** x2 and x4 are removed as choices. x2 ignored the answers, and x4 differed only by leaving out the plan. x10 is what the app is for.

| Choice | Contents |
| --- | --- |
| **x10, always on** | The person's idea and answers. In Antigravity it starts with `/plan`, asks what is unclear, waits for an OK, then builds and checks one part at a time. In schoolwork, the chatbot asks up to three questions first and teaches in steps. |
| **Skip the plan** or **skip the coaching** | The same idea and answers, ending with a check instead. For tiny jobs. |

### Example: Build or add something, plan skipped
Before: `make a login page`

After:
> make a login page
> Build only what I asked for, and keep it simple.
> This is an existing project. Look at how it works first, and match its style.
> How I will know it works: I can log in, and a wrong password shows a message.
> Keep the current look and layout.
> When you finish, run it, check that it works, and tell me in simple words what you changed.

| Google's advice | Our question |
| --- | --- |
| Goal | What do you want to build or add? |
| Scope and inputs | Where are you starting? Where will it run? What should the first version do? Where will its information come from? |
| Constraints | What should it be careful with? (existing projects only) |
| Verification | How will you know it works? |

### Example: Explain it to me, coaching skipped
Before: `explain photosynthesis`

After:
> Explain photosynthesis to me. I am in Grade 9. I already know that plants need sunlight, but I am confused about what happens to the carbon dioxide. Use simple words and one everyday example. Keep it short. Then ask me one question to check that I understand.

### Rules for prompts
- The student's own words are never changed or removed.
- Skipped questions add nothing. The app never makes up a detail.
- Plain sentences, without role-play or "you are a world-class expert".
- In schoolwork, prompts ask for hints and feedback. Check my draft asks for comments, not a rewrite.
- Schoolwork prompts are the same for every chatbot, because we have no evidence that they need to differ.

## Data
The idea and answers stay in the browser tab. They survive a refresh and are gone when the tab closes. The theme follows the device. The hosting service can still see normal visit details such as an IP address, and the privacy text says so.

Once the student pastes the prompt, the chatbot's own privacy rules apply. The app says this beside the Copy button.

## How we test it
| What | How |
| --- | --- |
| Prompt rules | Tests for every mode, with and without the plan, with all, some and no answers, long text, and text in Filipino |
| Privacy check | Real-looking examples, and normal schoolwork that must not trigger it |
| Nothing is sent | Playwright records all requests while typing, and searches them for the typed text |
| Phone and accessibility | 360 pixels wide, keyboard only, contrast, and a real phone |
| Better answers | The student test below |

### The Antigravity test, first
1. Each of 5 testers, all 18 or over, brings 2 small tasks and writes their own prompt first.
2. They use the trial to make the powered-up version.
3. Both prompts run on two equal copies of the same project, with the same model.
4. Someone else labels the results A and B in random order. The tester tries both and picks one.
5. For at least 3 tasks, also run the tester's own words with `/grill-me` or `/plan`.
6. Note how many follow-up messages each version needed. Spread the runs out, because the free limit is weekly.

### The schoolwork test, second
1. Each of 5 students brings 2 real tasks and writes their own prompt first.
2. They use the trial to make the powered-up version.
3. Both prompts run in new chats, in the same chatbot on a free plan.
4. Someone else labels the answers A and B in random order. The student picks the more useful one and says why.
5. For at least 3 tasks, also compare with the chatbot's own study mode.

**8 or more of 10:** continue. **6 or 7:** improve the questions and test again. **5 or fewer:** stop and rethink. The same limits apply to both tests. If a built-in command or study mode clearly wins, consider making the app a simple guide to those instead. A failed schoolwork test removes only that option.

Testers under 18 need a parent's consent. Record no names. Claude is used only by testers of 18 and over.

## Decisions
| Decision | Why | What would change our mind |
| --- | --- | --- |
| No AI inside the app | Free, private, no keys | The trial fails because fixed questions are too general |
| Antigravity comes first | It is the reason for the name, and the weekly limit makes good prompts matter more | The Antigravity test fails |
| x10 is always on | The user's first try showed that the lower levels added little | Testers find the plan step too slow for normal jobs |
| Copy and a plain link | Safer, and works with any chatbot | None expected |
| Claude is marked 18+ | Anthropic's terms | The terms change |
| No claims about grades | The studies do not support it | A proper learning study |
| Original art only | Dragon Ball characters and art belong to others | Permission from the owner |

**Still open, for the user:** the public name. "Kaioken" comes from Dragon Ball, so a different name is safer for a public student app. This can wait until after the trial.

## Risks and unknowns
| Risk | What we do |
| --- | --- |
| **`/plan`, `/grill-me` and study modes are already good enough.** Biggest risk. | Compare with them in the trial, before the full build |
| Questions feel like homework | Three, or five when building something, tap answers, always skippable |
| Students still ask for finished work | Default to guidance. We cannot control the chatbot. |
| The chatbot ignores the instructions | Try each mode in Antigravity, or in ChatGPT and Gemini, before release |
| Antigravity's commands change | Keep `/plan` in one place, and recheck it before each release |
| The personal details warning misses something | Say "check for personal details", never "safe" |
| School rules differ | Tell students to follow their teacher's rules |

## Sprint plan
| Sprint | Task | Blocked by |
| --- | --- | --- |
| Trial | [01 Clickable trial](tasks/01-clickable-trial.md) | Approval |
| Trial | [02 Antigravity and schoolwork tests](tasks/02-student-test.md) | 01 |
| 1 | [03 Prompt builder and Antigravity modes](tasks/03-prompt-builder.md) | 02 passes |
| 1 | [04 Privacy check and AI note](tasks/04-privacy-and-note.md) | 03 |
| 1 | [05 Schoolwork modes](tasks/05-more-modes.md) | 03 |
| 2 | [06 Final look and accessibility](tasks/06-look-and-accessibility.md) | 04, 05 |
| 2 | [07 Release and honest README](tasks/07-release.md) | 06, and a name |
