// Every question, answer and sentence the app can add. Words only: the rules are in domain/buildPrompt.ts.

export type GroupId = 'antigravity' | 'schoolwork';
export type ModeId = 'build' | 'fix' | 'explain' | 'check';

export interface Question {
  id: string;
  ask: string;
  /** What this answer does for the prompt. */
  why: string;
  tip?: string;
  /** Answers to tap, and the sentence each one adds. */
  options?: { label: string; adds: string }[];
  /** Only one option can be picked. */
  single?: boolean;
  /** Example text for the box. No box without it. */
  hint?: string;
  /** Turns typed text into a sentence. */
  wrap?: (typed: string) => string;
  /** Typed text comes before the picked options. */
  typedFirst?: boolean;
  /** Builds the whole sentence, when options and text depend on each other. */
  say?: (picked: string[], typed: string) => string;
  /** Asked only when this start option is picked. */
  onlyFor?: string;
}

export interface Mode {
  group: GroupId;
  name: string;
  ask: string;
  hint: string;
  examples: string[];
  goal: Line;
  /** Ending when the plan or coaching is skipped. */
  quick: Line;
  /** The normal ending: plan first, or coach first. */
  full: Line;
  /** Has a box for the student's own work. */
  takesWork?: boolean;
  questions: Question[];
}
export interface Line { text: string; why: string }

export const GROUPS: Record<GroupId, { name: string; intro: string; skip: string; care: string; note: string }> = {
  antigravity: {
    name: 'Antigravity',
    intro: 'Type it rough. A few quick answers turn it into a prompt Antigravity can plan from.',
    skip: 'Tiny job? Skip the plan',
    care: 'Leave out passwords and API keys.',
    note: 'Antigravity is for ages 18 and over. Its free plan has a weekly limit.',
  },
  schoolwork: {
    name: 'Schoolwork',
    intro: 'Type it rough. A few quick answers turn it into a prompt that helps you learn, in any chatbot.',
    skip: 'In a hurry? Skip the coaching',
    care: 'Leave out names, phone numbers and passwords.',
    note: "Follow your teacher's rules on using AI. The chatbot has its own privacy rules.",
  },
};

const LEVEL: Question = {
  id: 'level',
  ask: 'What level are you in?',
  why: 'Sets how hard the words and ideas should be.',
  single: true,
  options: [
    { label: 'Grade 7 or 8', adds: 'I am in Grade 7 or 8.' },
    { label: 'Grade 9 or 10', adds: 'I am in Grade 9 or 10.' },
    { label: 'Senior high', adds: 'I am in senior high school.' },
    { label: 'College', adds: 'I am in college.' },
  ],
};
export const NEW = 'New project';
export const EXISTING = 'My existing project';
const HONEST = 'Never use made-up information without telling me.';

export const MODES: Record<ModeId, Mode> = {
  build: {
    group: 'antigravity',
    name: 'Build something',
    ask: 'What do you want to build?',
    hint: 'an app that helps me split bills with friends',
    examples: ['a website that shows my photos', 'a quiz game about Philippine history', 'an app that tracks my weekly allowance'],
    goal: { text: 'Build only what I asked for, and keep it simple.', why: 'Stops extra features you did not ask for, which also use up your weekly limit.' },
    quick: { text: 'When you finish, run it, check that it works, and tell me in simple words what you changed.', why: 'Makes it test its own work instead of only saying it is done.' },
    full: {
      text: 'Ask me about anything unclear or missing, then show me the plan and wait for my OK. After that, build one part at a time and run it to check that it works. Explain each part in simple words, because I am learning.',
      why: 'You approve each step, and you learn how it works.',
    },
    questions: [
      {
        id: 'start',
        ask: 'Where are you starting?',
        why: 'Tells it what it is working with, so it does not guess.',
        single: true,
        options: [{ label: NEW, adds: '' }, { label: EXISTING, adds: '' }],
        hint: 'Tools, like React or Python. Not sure? Leave it empty',
        say(picked, typed) {
          const tools = typed.replace(/[.\s]+$/, '');
          if (picked.includes(NEW)) return `This is a new project. ${tools ? `Use ${tools}, and keep the setup beginner-friendly.` : 'Pick beginner-friendly tools and tell me why you chose them.'}`;
          if (picked.includes(EXISTING)) return `This is an existing project${tools ? ` made with ${tools}` : ''}. Look at how it works first, and match its style.`;
          return tools ? `Use ${tools}.` : '';
        },
      },
      {
        id: 'where',
        onlyFor: NEW,
        ask: 'Where will it run?',
        why: 'Decides which tools fit, so it does not build for the wrong place.',
        single: true,
        options: [
          { label: 'Browser', adds: 'It should run in the browser.' },
          { label: 'Phone', adds: 'It should run as an app on a phone.' },
          { label: 'Computer', adds: 'It should run as an app on my computer.' },
          { label: 'Not sure yet', adds: 'I am not sure where it should run. Suggest what is easiest to build and test.' },
        ],
      },
      {
        id: 'first',
        ask: 'What should the first version do?',
        why: 'A small first version gets finished. A huge one uses up your limit halfway.',
        tip: 'Big idea? Start with the smallest part you would enjoy using.',
        options: [{ label: 'Help me choose', adds: 'Suggest the smallest version that is still useful or fun, and list what to leave for later.' }],
        hint: 'one batter against one pitcher for half an inning',
        wrap: (t) => `First version only: ${t}`,
        typedFirst: true,
      },
      {
        id: 'data',
        ask: 'Where will its information come from?',
        why: 'Without this, an app can look finished but run on made-up information.',
        single: true,
        options: [
          { label: 'I will type it in', adds: 'I will type the information in myself.' },
          { label: 'From the internet', adds: `It needs real information from the internet. First find a free source and show me that it works. ${HONEST}` },
          { label: 'Not sure', adds: `I am not sure where its information will come from. Give me options before you build. ${HONEST}` },
          { label: 'Made-up is fine for now', adds: 'Made-up information is fine for now. Label it clearly, so I can replace it later.' },
          { label: 'It needs none', adds: 'It does not need any outside information.' },
        ],
        hint: 'A website or file you already have in mind',
        wrap: (t) => `Use this source: ${t}`,
      },
      {
        id: 'done',
        ask: 'How will you know it works?',
        why: 'So it can tell when it is finished, and so can you.',
        tip: 'Pick a test, or describe something you can see or try.',
        options: [
          { label: 'Use it start to finish', adds: 'It works when I can use it from start to finish without problems.' },
          { label: 'Show me it working', adds: 'Show it to me working with a real example.' },
          { label: 'Check its answers', adds: 'Test its answers on examples where the right answer is already known, and tell me how often it was right.' },
          { label: 'Try mistakes', adds: 'Try wrong and empty input too, and make sure it shows a clear message.' },
        ],
        hint: 'a wrong password shows a message',
        wrap: (t) => `How I will know it works: ${t}`,
        typedFirst: true,
      },
      {
        id: 'keep',
        onlyFor: EXISTING,
        ask: 'What should it be careful with?',
        why: 'Protects the parts that already work.',
        options: [
          { label: 'Keep my design', adds: 'Keep the current look and layout.' },
          { label: 'Ask before installing', adds: 'Ask me before you install anything new.' },
          { label: 'Do not delete files', adds: 'Do not delete files without asking me.' },
        ],
        hint: 'Something to leave alone, like the sign-up page',
        wrap: (t) => `Do not change: ${t}`,
      },
    ],
  },
  fix: {
    group: 'antigravity',
    name: 'Fix a problem',
    ask: 'What is broken?',
    hint: 'the login button does nothing',
    examples: ['my page is blank after I log in', 'the total in my cart is wrong', 'the menu does not open on my phone'],
    goal: { text: 'Find the cause before you change anything, and fix only this problem.', why: 'Stops it from changing random things until the error goes away.' },
    quick: { text: 'After the fix, repeat the steps to check that the problem is gone. Then tell me in simple words what caused it.', why: 'Proves the fix works, and helps you avoid the same bug.' },
    full: {
      text: 'Ask me about anything unclear. Tell me what you think the cause is and how you will check it, and wait for my OK before you fix it. After the fix, repeat the steps to check that the problem is gone, and explain the cause in simple words.',
      why: 'You learn how to find the bug, not only how to remove it.',
    },
    questions: [
      {
        id: 'now',
        ask: 'What happens now?',
        why: 'The exact error is the best clue it can get.',
        options: [
          { label: 'I see an error', adds: 'I see an error message.' },
          { label: 'Nothing happens', adds: 'Nothing happens.' },
          { label: 'It worked before', adds: 'It worked before.' },
        ],
        hint: 'Paste the error, or describe it',
        wrap: (t) => `What I see: ${t}`,
      },
      { id: 'want', ask: 'What should happen instead?', why: 'So it can tell when it is fixed, and so can you.', hint: 'it opens the home page', wrap: (t) => `What should happen: ${t}` },
      { id: 'spot', ask: 'Where does it happen?', why: 'Less searching, so it uses less of your limit.', tip: 'Once you are in Antigravity, you can type @ to pick a file.', hint: 'the login page, or login.js', wrap: (t) => `Where to look: ${t}` },
    ],
  },
  explain: {
    group: 'schoolwork',
    name: 'Explain it to me',
    ask: 'What do you want to understand?',
    hint: 'why the sky is blue',
    examples: ['how photosynthesis works', 'why World War I started', 'how to solve quadratic equations'],
    goal: { text: 'Help me understand this, so I can explain it in my own words.', why: 'Says you want to learn it, not just get an answer.' },
    quick: { text: 'Use short paragraphs and simple words. At the end, ask me one question to check that I understood.', why: 'Keeps the answer easy to read, and lets you test yourself.' },
    full: {
      text: 'Before you explain, ask me up to three questions, one at a time, and wait for my answers. Then teach me in small steps, and check that I understand each step before the next one.',
      why: 'The chatbot finds out what you know first, then teaches at your pace.',
    },
    questions: [
      LEVEL,
      {
        id: 'stuck',
        ask: 'What part is confusing?',
        why: 'Spends the answer on the part you need.',
        options: [
          { label: 'All of it', adds: 'I am new to all of this.' },
          { label: 'The words', adds: 'The special words confuse me.' },
          { label: 'How it works', adds: 'I do not get how or why it works.' },
          { label: 'Solving problems', adds: 'I do not know how to use it to solve problems.' },
        ],
        hint: 'Or say it yourself',
        wrap: (t) => `The part that confuses me: ${t}`,
      },
      {
        id: 'how',
        ask: 'What would help you most?',
        why: 'Gets the explanation in a form that works for you.',
        options: [
          { label: 'Everyday example', adds: 'Use an example from everyday life.' },
          { label: 'Step by step', adds: 'Go step by step.' },
          { label: 'Compare things', adds: 'Compare it with something I may already know.' },
        ],
      },
    ],
  },
  check: {
    group: 'schoolwork',
    name: 'Check my draft',
    ask: 'What did you write?',
    hint: 'my essay about climate change',
    examples: ['my essay about social media', 'my lab report on plant growth', 'my speech about friendship'],
    takesWork: true,
    goal: { text: 'Give me feedback, but do not rewrite it for me. I want to fix it myself.', why: 'Keeps the work yours. You get comments, not a new essay.' },
    quick: {
      text: 'Tell me one thing that works well, then the three most important things to improve. For each one, quote the part, explain the problem, and give me a hint.',
      why: 'You get a short list to act on, not a wall of comments.',
    },
    full: {
      text: 'Before you comment, ask me up to three questions about my draft, one at a time, and wait for my answers. Then go through one problem at a time, and let me try to fix it before you go on.',
      why: 'You fix it with a coach, one problem at a time.',
    },
    questions: [
      LEVEL,
      { id: 'task', ask: 'What did your teacher ask for?', why: 'The chatbot cannot see your assignment. Now it can check against it.', hint: '500 words, give two causes', wrap: (t) => `My teacher's instructions: ${t}` },
      {
        id: 'focus',
        ask: 'What should it look at?',
        why: 'Points the feedback at what you care about.',
        options: [
          { label: 'My ideas', adds: 'Check if my ideas are clear and well supported.' },
          { label: 'The order', adds: 'Check if the order makes sense.' },
          { label: 'Grammar', adds: 'Point out grammar mistakes and explain the rule.' },
          { label: 'The instructions', adds: 'Check if I followed the instructions.' },
        ],
      },
    ],
  },
};
export const modesIn = (group: GroupId) => (Object.keys(MODES) as ModeId[]).filter((id) => MODES[id].group === group);
