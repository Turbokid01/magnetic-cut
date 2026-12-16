// Keyboard utilities for global shortcuts

type KeyHandler = (event: KeyboardEvent) => void;

let handlers: Map<string, KeyHandler[]> = new Map();
let enabled = true;

export function init(handler: KeyHandler) {
  handlers.set('global', [handler]);
  window.addEventListener('keydown', handleKeyDown);
  window.addEventListener('keyup', handleKeyUp);
}

export function destroy() {
  window.removeEventListener('keydown', handleKeyDown);
  window.removeEventListener('keyup', handleKeyUp);
  handlers.clear();
}

export function registerHandler(id: string, handler: KeyHandler) {
  if (!handlers.has(id)) handlers.set(id, []);
  handlers.get(id)!.push(handler);
}

export function unregisterHandler(id: string) {
  handlers.delete(id);
}

export function setEnabled(enabled_: boolean) {
  enabled = enabled_;
}

function handleKeyDown(event: KeyboardEvent) {
  if (!enabled) return;

  // Don't handle keys when typing in inputs
  const target = event.target as HTMLElement;
  if (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable) {
    // Still allow some global shortcuts
    if (!isGlobalShortcut(event)) return;
  }

  const key = getKeyString(event);
  const handlersForKey = handlers.get(key) || handlers.get('global') || [];

  for (const handler of handlersForKey) {
    handler(event);
  }
}

function handleKeyUp(event: KeyboardEvent) {
  // Handle key release if needed (e.g., for K hold)
}

function isGlobalShortcut(event: KeyboardEvent): boolean {
  const key = event.key.toLowerCase();
  const globalKeys = ['j', 'k', 'l', ' ', 'a', 'p', 't', 'b', 'h', 'z', 'r', 'q', 'w', 'e', 'd'];
  return globalKeys.includes(key) || event.code.startsWith('Arrow') || event.code === 'Space';
}

function getKeyString(event: KeyboardEvent): string {
  const parts: string[] = [];
  if (event.ctrlKey) parts.push('ctrl');
  if (event.metaKey) parts.push('meta');
  if (event.shiftKey) parts.push('shift');
  if (event.altKey) parts.push('alt');
  parts.push(event.key.toLowerCase());
  return parts.join('+');
}

export function isMac(): boolean {
  return navigator.platform.toUpperCase().indexOf('MAC') >= 0;
}

export function getModifierKey(): string {
  return isMac() ? '⌘' : 'Ctrl';
}

export function formatShortcut(key: string): string {
  return `${getModifierKey()}+${key.toUpperCase()}`;
}