# Chapter 4: Results

## Prototypes
| Question | What we saw | Verdict | Branch |
| --- | --- | --- | --- |
| Do short questions and a plan-first prompt make a clearly better prompt, in Antigravity first and in schoolwork second? | The page works for all four modes, with and without the plan, in Edge. Copy matches the prompt, nothing typed is sent, and it fits a 360 pixel screen. Not yet tried on a real phone in Antigravity, or in a chatbot. | Waiting for the user, then task 02 | `proto/student-trial` |

### First try by the user, 2026-12-25
Idea: an app that helps pick bets in sports games, with Rust and Python. The prompt was judged by reading it, not by running it in Antigravity.

| Fault found | Change |
| --- | --- |
| "Beginner-friendly tools" contradicted "Rust and Python" | Named tools replace that advice |
| Nothing asked where the data comes from | New question, with a rule against made-up information |
| A finish line could be too weak to test | Ready-made tests to tap, such as checking answers against known results |
| "It is done when: if it can" read badly | Now "How I will know it works" |
| x2 ignored the answers without saying so | x2 and x4 removed, x10 always on |
| Long answers were cut off, and x10 showed a scrollbar | Boxes grow, scrollbar gone |

The trial is one file, `apps/student-web-prototype/index.html`, in the folder `Kaioken-AG-trial`. It is thrown away after the test.

## Sprint 1: the real app
Date: 2026-12-25

### Delivered
`apps/web`, with all four modes, the privacy warning, the "How I used AI" note and the final look. The page heats up from blue to red and the paper lifts as questions are answered. Ember, an original flame character, shows the same progress.

### Evidence
| Check | Result |
| --- | --- |
| Tests | 33 of 33 pass, including the betting app prompt word for word |
| Type check and build | Pass. One file, 489 kB, 199 kB compressed |
| Real browser, Edge | Copy gives the exact prompt. No page errors. The page asks no other server for anything. |
| Sizes 360, 768, 1024, 1280 and 1920 | No sideways scrolling, and no button under 44 pixels |
| Text contrast | At least 4.5 to 1 for the main text colours in both themes |

A browser check found one bug: answers that arrived at the same moment could overwrite each other. It was reproduced with a failing test, then fixed.

Before going online, the main path was also done by keyboard alone, and no movement ran with reduced motion on. The live page is identical to the tested build.

### Not checked yet
A real phone, a screen reader, other browsers, and the prompts inside Antigravity.

### Changes from the plan
Built before the tests with other people, by the user's decision.

### Second try by the user, 2026-12-25
Idea: a baseball game about the East Asia Baseball Cup 2026, with random teams. The prompt was judged by reading it, not by running it in Antigravity.

| Fault found | Change |
| --- | --- |
| "Never use made-up information" contradicted the random teams | New answer: "Made-up is fine for now" |
| Nothing kept a huge idea small | New question: "What should the first version do?" |
| Nothing said where it runs | New question for new projects: "Where will it run?" |
| No good test for a game or app | New test to tap: "Use it start to finish" |

All 35 tests pass. The idea is now one of them.
