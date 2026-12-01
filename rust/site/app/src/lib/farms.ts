// The bot's farms API, for the signed-in player's own picks.
import { ApiError, ask } from './api';

export interface FarmsAnswer {
  farms: string[];
  note: string;
}

function readAnswer(body: Record<string, unknown>): FarmsAnswer {
  if (!Array.isArray(body.farms)) throw new ApiError(0, 'Something went wrong. Please try again.');
  return { farms: body.farms.map(String), note: typeof body.note === 'string' ? body.note : '' };
}

export const getFarms = async (): Promise<FarmsAnswer> => readAnswer(await ask('api/farms', { cache: 'no-store' }));

export const changeFarm = async (mechanic: string, farming: boolean): Promise<FarmsAnswer> =>
  readAnswer(
    await ask('api/farms', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ mechanic, farming }),
    }),
  );
