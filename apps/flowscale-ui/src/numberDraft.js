export function numberFromDraft(draft, min, max) {
  if (typeof draft === 'string' && !draft.trim()) return null;
  const value = Number(draft);
  if (!Number.isFinite(value)) return null;
  return Number(Math.min(max ?? Infinity, Math.max(min ?? -Infinity, value)).toFixed(3));
}
