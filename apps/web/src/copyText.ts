/** Copies text, also in browsers that block the modern way. Returns false when nothing worked. */
export async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    const box = document.createElement('textarea');
    box.value = text;
    box.style.cssText = 'position:fixed;opacity:0';
    document.body.append(box);
    const before = document.activeElement as HTMLElement | null;
    box.select();
    let ok = false;
    try {
      ok = document.execCommand('copy');
    } catch {
      /* reported through the return value */
    }
    box.remove();
    before?.focus();
    return ok;
  }
}
