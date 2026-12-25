import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { App } from './App';

const writeText = vi.fn();
beforeEach(() => {
  sessionStorage.clear();
  writeText.mockReset().mockResolvedValue(undefined);
  Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText } });
  // jsdom has neither. Reduced motion keeps the tests on the steady path.
  window.matchMedia = ((query: string) => ({ matches: query.includes('reduce'), addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} })) as never;
});
afterEach(cleanup);
const type = (label: string, value: string) => fireEvent.change(screen.getByLabelText(label), { target: { value } });
const press = (name: string) => fireEvent.click(screen.getByRole('button', { name }));

it('copies the whole prompt and then says what to do next', async () => {
  render(<App />);
  expect(screen.getByRole('button', { name: 'Copy my prompt' })).toHaveProperty('disabled', true);
  type('What do you want to build?', 'a quiz game');
  press('New project');
  press('Copy my prompt');
  await screen.findByText('Your prompt is copied.');
  expect(writeText.mock.calls[0]![0]).toMatch(/^\/plan a quiz game\nBuild only.*\nThis is a new project\. Pick beginner-friendly/);
  await screen.findByText('Open an empty folder in Antigravity.');
});

it('keeps each draft when you switch, and after a refresh', () => {
  const { unmount } = render(<App />);
  type('What do you want to build?', 'a quiz game');
  press('Schoolwork');
  type('What do you want to understand?', 'gravity');
  press('Antigravity');
  expect(screen.getByLabelText('What do you want to build?')).toHaveProperty('value', 'a quiz game');
  unmount();
  render(<App />);
  expect(screen.getByLabelText('What do you want to build?')).toHaveProperty('value', 'a quiz game');
});

it('can undo starting over', () => {
  render(<App />);
  type('What do you want to build?', 'a quiz game');
  press('Start over');
  expect(screen.getByLabelText('What do you want to build?')).toHaveProperty('value', '');
  press('Undo start over');
  expect(screen.getByLabelText('What do you want to build?')).toHaveProperty('value', 'a quiz game');
});

it('explains a highlight, warns about private details, and still lets you copy', () => {
  render(<App />);
  type('What do you want to build?', 'a page that mails ana.cruz@example.com');
  press('Build only what I asked for, and keep it simple.');
  expect(screen.getByText(/Stops extra features/)).toBeTruthy();
  expect(screen.getByText(/looks like it has an email address/)).toBeTruthy();
  expect(screen.getByRole('button', { name: 'Copy my prompt' })).toHaveProperty('disabled', false);
});

it('says so when the browser blocks copying', async () => {
  writeText.mockRejectedValue(new Error('blocked'));
  render(<App />);
  type('What do you want to build?', 'a quiz game');
  press('Copy my prompt');
  await waitFor(() => expect(screen.getByText(/blocked copying/)).toBeTruthy());
});

it('keeps every answer when several arrive at the same moment', () => {
  render(<App />);
  type('What do you want to build?', 'a quiz game');
  act(() => {
    for (const name of ['New project', 'From the internet', 'Show me it working', 'Try mistakes']) screen.getByRole('button', { name }).click();
  });
  expect(screen.getByText('3 of 5 answered. Skip any you like.')).toBeTruthy();
  expect(screen.getByRole('button', { name: /^Show it to me working.*Try wrong and empty/ })).toBeTruthy();
});
