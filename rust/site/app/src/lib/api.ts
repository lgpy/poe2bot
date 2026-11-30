// Requests to the bot's own server.
export class ApiError extends Error {
  readonly status: number;
  constructor(status: number, message: string) {
    super(message);
    this.status = status;
  }
}

const text = (v: unknown): string => (typeof v === 'string' ? v : '');

/** The answer as an object. Anything but success is an ApiError with words for the player. */
export async function ask(url: string, init: RequestInit): Promise<Record<string, unknown>> {
  let response: Response;
  let body: unknown;
  try {
    response = await fetch(url, init);
    body = await response.json();
  } catch {
    throw new ApiError(0, 'Couldn\u{2019}t reach the bot. Please try again.');
  }
  const answer = (body ?? {}) as Record<string, unknown>;
  if (!response.ok) throw new ApiError(response.status, text(answer.error) || 'Something went wrong. Please try again.');
  return answer;
}
