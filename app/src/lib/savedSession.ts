/**
 * Copia della chiave di sessione fuori dal cookie.
 *
 * Il telefono a volte perde il cookie (Safari, icona sulla schermata Home, pulizia del browser) anche se il PC ricorda ancora il
 * dispositivo. Dopo l'associazione la pagina tiene qui una copia della chiave; se il cookie manca la rimanda a `/pair/restore` e il PC
 * rimette il cookie, senza nuovo codice. Se il PC risponde 401 (dispositivo revocato o sconosciuto) la copia si cancella.
 *
 * Il nome non comincia con `aurora-` ne' `aurora.`: cosi' non viene copiato sul server con le preferenze e non finisce nei rapporti.
 */

export const SESSION_KEY = 'sessione-aurora';

type Store = Pick<Storage, 'getItem' | 'setItem' | 'removeItem'> | null;
type Fetch = (input: string, init?: RequestInit) => Promise<Response>;

const isToken = (t: unknown): t is string => typeof t === 'string' && /^[0-9a-f]{64}$/.test(t);

export function savedToken(storage: Store): string | null {
  try {
    const t = storage?.getItem(SESSION_KEY);
    return isToken(t) ? t : null;
  } catch {
    return null;
  }
}

export function saveToken(storage: Store, token: unknown): void {
  if (!isToken(token)) return;
  try {
    storage?.setItem(SESSION_KEY, token);
  } catch {
    // archivio pieno o vietato (navigazione privata): resta solo il cookie
  }
}

export function forgetToken(storage: Store): void {
  try {
    storage?.removeItem(SESSION_KEY);
  } catch {
    // niente da fare
  }
}

/**
 * Prova a rimettere il cookie con la copia salvata. `true` = cookie rimesso. Un 401 cancella la copia (revocata dal PC);
 * gli altri errori (rete, PC spento) la lasciano per la prossima volta.
 */
export async function restoreSession(storage: Store, doFetch: Fetch, base = '/api/v1'): Promise<boolean> {
  const token = savedToken(storage);
  if (!token) return false;
  let response: Response;
  try {
    response = await doFetch(`${base}/pair/restore`, {
      method: 'POST',
      credentials: 'include',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ token }),
    });
  } catch {
    return false;
  }
  if (response.ok) return true;
  if (response.status === 401) forgetToken(storage);
  return false;
}
