import { describe, expect, it, vi } from 'vitest';
import { forgetToken, restoreSession, saveToken, savedToken, SESSION_KEY } from './savedSession';
import { isPhoneOwn } from './syncSettings';

const TOKEN = 'ab'.repeat(32);

function memory(): Storage {
  const m = new Map<string, string>();
  return {
    get length() {
      return m.size;
    },
    clear: () => m.clear(),
    getItem: (k) => m.get(k) ?? null,
    setItem: (k, v) => void m.set(k, v),
    removeItem: (k) => void m.delete(k),
    key: (i) => [...m.keys()][i] ?? null,
  };
}

describe('copia della chiave di sessione', () => {
  it('salva solo una chiave di 64 cifre esadecimali', () => {
    const s = memory();
    saveToken(s, 'non valida');
    saveToken(s, 42);
    expect(savedToken(s)).toBeNull();
    saveToken(s, TOKEN);
    expect(savedToken(s)).toBe(TOKEN);
    forgetToken(s);
    expect(savedToken(s)).toBeNull();
  });

  it('una chiave rovinata nel browser non si usa', () => {
    const s = memory();
    s.setItem(SESSION_KEY, `${TOKEN}x`);
    expect(savedToken(s)).toBeNull();
  });

  it('il nome non viene copiato sul server con le preferenze (non comincia con aurora- o aurora.)', () => {
    expect(SESSION_KEY.startsWith('aurora-') || SESSION_KEY.startsWith('aurora.')).toBe(false);
    expect(isPhoneOwn(SESSION_KEY)).toBe(false);
  });

  it('senza copia non chiama il PC', async () => {
    const f = vi.fn();
    expect(await restoreSession(memory(), f)).toBe(false);
    expect(f).not.toHaveBeenCalled();
  });

  it('chiave valida: il PC rimette il cookie, la chiave va nel corpo e mai nell indirizzo', async () => {
    const s = memory();
    saveToken(s, TOKEN);
    const f = vi.fn().mockResolvedValue(new Response(null, { status: 204 }));
    expect(await restoreSession(s, f)).toBe(true);
    const [url, init] = f.mock.calls[0] as [string, RequestInit];
    expect(url).toBe('/api/v1/pair/restore');
    expect(url).not.toContain(TOKEN);
    expect(init.method).toBe('POST');
    expect(JSON.parse(init.body as string)).toEqual({ token: TOKEN });
    expect(savedToken(s)).toBe(TOKEN);
  });

  it('chiave revocata dal PC (401): si cancella', async () => {
    const s = memory();
    saveToken(s, TOKEN);
    const f = vi.fn().mockResolvedValue(new Response(null, { status: 401 }));
    expect(await restoreSession(s, f)).toBe(false);
    expect(savedToken(s)).toBeNull();
  });

  it('PC spento o errore di rete: la chiave resta per la prossima volta', async () => {
    const s = memory();
    saveToken(s, TOKEN);
    expect(await restoreSession(s, vi.fn().mockRejectedValue(new TypeError('rete')))).toBe(false);
    expect(await restoreSession(s, vi.fn().mockResolvedValue(new Response(null, { status: 500 })))).toBe(false);
    expect(await restoreSession(s, vi.fn().mockResolvedValue(new Response(null, { status: 403 })))).toBe(false);
    expect(savedToken(s)).toBe(TOKEN);
  });
});
