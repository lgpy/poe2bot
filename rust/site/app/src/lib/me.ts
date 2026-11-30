/** The bot's answer to api/me. */
export type Me = { signedIn: false } | { signedIn: true; name: string; player: string };

/** Null for anything else, such as a static host answering with the page itself. */
export function readMe(body: unknown): Me | null {
  if (typeof body !== 'object' || body === null || !('signedIn' in body)) return null;
  if (body.signedIn === false) return { signedIn: false };
  if (body.signedIn !== true || !('name' in body) || !('player' in body)) return null;
  const { name, player } = body;
  return typeof name === 'string' && typeof player === 'string' ? { signedIn: true, name, player } : null;
}
