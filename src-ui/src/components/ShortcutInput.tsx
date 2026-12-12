import { useEffect, useRef, useState } from 'react';

interface ShortcutInputProps {
  value: string;
  onCommit: (next: string) => Promise<void> | void;
}

const ACCELERATOR_MODIFIER_KEYS = new Set([
  'Control',
  'Shift',
  'Alt',
  'Meta',
  'OS',
  'Hyper',
  'Super',
]);

function normalizeKey(event: KeyboardEvent): string | null {
  if (ACCELERATOR_MODIFIER_KEYS.has(event.key)) {
    return null;
  }
  const key = event.key;
  if (/^[a-z]$/.test(key)) return key.toUpperCase();
  if (/^[A-Z]$/.test(key)) return key;
  if (/^[0-9]$/.test(key)) return key;
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(key)) return key;

  switch (key) {
    case ' ':
      return 'Space';
    case 'ArrowUp':
      return 'Up';
    case 'ArrowDown':
      return 'Down';
    case 'ArrowLeft':
      return 'Left';
    case 'ArrowRight':
      return 'Right';
    case 'Enter':
      return 'Return';
    case 'Tab':
    case 'Backspace':
    case 'Delete':
    case 'Insert':
    case 'Home':
    case 'End':
    case 'PageUp':
    case 'PageDown':
    case 'PrintScreen':
    case 'ScrollLock':
    case 'Pause':
    case 'CapsLock':
    case 'NumLock':
      return key;
    case '+':
      return 'Plus';
    case '-':
      return 'Minus';
    case '=':
      return 'Equal';
    case ',':
      return 'Comma';
    case '.':
      return 'Period';
    case '/':
      return 'Slash';
    case '\\':
      return 'Backslash';
    case ';':
      return 'Semicolon';
    case "'":
      return 'Quote';
    case '`':
      return 'Backquote';
    case '[':
      return 'BracketLeft';
    case ']':
      return 'BracketRight';
    default:
      // Fall back to event.code for anything we didn't enumerate.
      // Strip the "Key"/"Digit" prefixes Chromium uses.
      if (event.code.startsWith('Key')) return event.code.slice(3);
      if (event.code.startsWith('Digit')) return event.code.slice(5);
      return event.code || null;
  }
}

function buildAccelerator(event: KeyboardEvent): string | null {
  const key = normalizeKey(event);
  if (!key) return null;

  const parts: string[] = [];
  if (event.ctrlKey || event.metaKey) parts.push('CommandOrControl');
  if (event.altKey) parts.push('Alt');
  if (event.shiftKey) parts.push('Shift');
  parts.push(key);
  return parts.join('+');
}

function displayAccelerator(spec: string): string {
  return spec
    .replace(/CommandOrControl/g, '⌘/Ctrl')
    .replace(/\+/g, ' + ');
}

export default function ShortcutInput({ value, onCommit }: ShortcutInputProps) {
  const [recording, setRecording] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const buttonRef = useRef<HTMLButtonElement | null>(null);

  useEffect(() => {
    if (!recording) return;

    const handleKeyDown = async (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();

      if (e.key === 'Escape') {
        setRecording(false);
        setError(null);
        return;
      }

      const accel = buildAccelerator(e);
      if (!accel) return; // Still waiting for a non-modifier key
      if (accel === value) {
        setRecording(false);
        return;
      }

      try {
        await onCommit(accel);
        setError(null);
      } catch (err) {
        setError(String(err instanceof Error ? err.message : err));
      } finally {
        setRecording(false);
      }
    };

    window.addEventListener('keydown', handleKeyDown, true);
    return () => window.removeEventListener('keydown', handleKeyDown, true);
  }, [recording, value, onCommit]);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', alignItems: 'flex-end', gap: '4px' }}>
      <button
        ref={buttonRef}
        className="btn"
        onClick={() => {
          setError(null);
          setRecording(true);
        }}
        style={{
          background: recording ? 'var(--accent)' : 'var(--bg-tertiary)',
          color: recording ? 'white' : 'var(--text-primary)',
          padding: '4px 10px',
          borderRadius: '4px',
          fontFamily: 'monospace',
          fontSize: '13px',
          minWidth: '160px',
        }}
        title={recording ? 'Press the key combo (Esc to cancel)' : 'Click and press a key combo'}
      >
        {recording ? 'Press keys… (Esc to cancel)' : displayAccelerator(value)}
      </button>
      {error && (
        <small style={{ color: 'var(--danger, #e57373)', maxWidth: '260px', textAlign: 'right' }}>
          {error}
        </small>
      )}
    </div>
  );
}
