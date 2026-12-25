# Chapter 2: Related work

> **Changed on 2026-12-25:** the user chose Antigravity first, with schoolwork as a second option. The first approved version covered schoolwork only.

Researched 2026-12-25 from the linked pages. Study results marked † were read from the abstract or a summary, not the full paper. No rival product was tested by hand.

## Questions we asked
1. What do students already have for free?
2. Do better prompts lead to better answers, and to more learning?
3. What do free plans and age rules allow?
4. What do Philippine schools ask of students who use AI?
5. What does Antigravity already offer, and what does Google say about prompting it?

## Similar products
| Product | What it does well | What it lacks for us | Source |
| --- | --- | --- | --- |
| ChatGPT study mode | Built for understanding a topic. On all ChatGPT plans. | Works only in ChatGPT, and the student must know to turn it on | [OpenAI](https://help.openai.com/en/articles/11780217-chatgpt-study-mode-faq) |
| Gemini Guided Learning | Goes step by step, asks open questions, makes quizzes | Works only in Gemini | [Google](https://blog.google/outreach-initiatives/education/guided-learning/) |
| SurePrompts for students | Free, no sign-up, and discourages handing in AI essays | Fixed templates to fill in. Some are paid. | [SurePrompts](https://sureprompts.com/ai-prompt-generator-for-students) |
| Taskade student generator | Uses subject, level and goal, and shows a quality score | The page does not explain what makes a prompt better. AI steps in a copy use credits. | [Taskade](https://www.taskade.com/apps/all/prompt-generator-s1ydp3u4gk4rca8k) |
| DocsBot generator | No login, covers many uses | Not made for students. Daily limits, and prompts may be published in its public library. | [DocsBot](https://docsbot.ai/tools/prompt/ai-prompt-generator) |

**The built-in study modes are the strongest rivals.** They are free and already inside the chatbot.

## Technical findings

### Antigravity
- **Prompts:** Google advises stating "the goal, constraints, and definition of done up front", and ending with a check that can be run ([Google](https://antigravity.google/docs/learn/prompting/)). Our questions follow this.
- **Free plan:** the quota refreshes weekly, and complex tasks use more of it. Google publishes no numbers ([Google](https://antigravity.google/docs/plans)). A wasted prompt therefore costs more here than in a chatbot with unlimited text.
- **Age and place:** 18 and over only. The Philippines is supported ([Google](https://antigravity.google/docs/faq)).
- **`/plan`** asks questions, drafts a plan and waits for the user to proceed ([Google](https://antigravity.google/docs/plan)). Our x10 starts with it.
- **`/grill-me`** interviews the user one question at a time, and `@` adds files ([codelab](https://codelabs.developers.google.com/getting-started-google-antigravity)).

**`/plan` and `/grill-me` are the strongest rivals here.** They are built in and can see the project. Our case rests on beginners who do not know them, on answering questions before any quota is used, and on learning why each part helps. The test must check this.

### Prompts, answers and learning
- Training 30 beginners to state their requirements clearly improved results by 20%, against 1% for usual prompt training ([study](https://arxiv.org/abs/2409.08775))†. This supports asking for missing details.
- In a trial in a first programming course, prompting lessons improved prompting skill, but exam scores did not differ between groups ([study](https://arxiv.org/html/2602.16033v1))†.
- A structured ChatGPT screen for 58 robotics students made no difference to performance or learning, and the habits stopped when the screen was removed ([study](https://arxiv.org/html/2507.07767v2))†. **This is the closest study to our idea, and a warning.**
- Tutors that guided with questions led to higher later learning gains than tutors that improved the prompt, although students found them less efficient ([study](https://arxiv.org/abs/2607.03303))†.
- Among nearly 1,000 high school maths students, plain GPT-4 raised practice scores by 48% but lowered exam scores by 17%. A version with safeguards raised practice scores by 127%, with exam scores about the same as without AI ([Wharton](https://knowledge.wharton.upenn.edu/article/without-guardrails-generative-ai-can-harm-education)).

So we may claim clearer requests and more useful answers, if our test shows it. **We may not claim better grades.**

### Free plans and ages
| Chatbot | Free plan | Minimum age |
| --- | --- | --- |
| ChatGPT | Unlimited everyday text, with abuse safeguards and separate limits for tools ([OpenAI](https://help.openai.com/en/articles/9275245-chatgpt-free-tier-faq)) | 13, with a parent's consent until 18 ([OpenAI](https://help.openai.com/en/articles/8313401-is-chatgpt-safe-for-all-ages)) |
| Gemini | Limits depend on use and refresh every 5 hours, up to a weekly limit ([Google](https://support.google.com/gemini/answer/16275805)) | 13 or the local age for personal accounts, 18 in the EEA, Switzerland and UK ([Google](https://support.google.com/gemini/answer/13278668)) |
| Claude | Limits every 5 hours and every week ([Anthropic](https://claude.com/pricing)) | 18, or higher where the law says so ([Anthropic](https://www.anthropic.com/legal/consumer-terms)) |

These rules change often, so the app shows no message counts.

### Opening a chatbot with the prompt filled in
Some chatbots accept a prompt inside a link. Researchers have used this to slip hidden instructions into ChatGPT ([Tenable](https://www.tenable.com/security/research/tra-2025-22)). It would also put the student's text in a web address. We use copy and a plain link instead.

### School rules in the Philippines
DepEd Order 003, s. 2026 allows AI as support. News reports say learners must disclose AI help in their work ([Manila Bulletin](https://mb.com.ph/2026/02/26/deped-sets-ai-rules-for-schools-puts-teachers-and-learners-at-the-center), [GMA](https://www.gmanetwork.com/news/topstories/nation/978018/deped-issues-ai-guidelines-for-basic-education-bans-facial-recognition-tools/story)). GMA also reports privacy checks and a registry for AI systems. We have not read the order itself, so check it before offering the app to schools.

## The gap we fill
In the pages we read, no product combined all of these:

1. Follows Antigravity's own prompting advice in plain questions, also works for schoolwork in any chatbot, and sends nothing the person types to us.
2. Asks only for the details that are missing.
3. Shows **why** each addition helps, so the student can do it alone next time.
4. In schoolwork, asks for guidance before answers, and helps the student disclose AI use.

The third point matters most, because the closest study found that habits stopped when the tool was gone.

## References
All sources are linked where they are used.
