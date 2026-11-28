/** Keys for rows data.json gives no id: `id` describes the row, and the count covers twins. */
export function keyed<T>(rows: readonly T[], id: (row: T) => string): { key: string; row: T }[] {
  const seen = new Map<string, number>();
  return rows.map((row) => {
    const base = id(row);
    const n = seen.get(base) ?? 0;
    seen.set(base, n + 1);
    return { key: `${base}|${n}`, row };
  });
}
