const IGNORED_MODIFIER_KEYS = new Set(['Control', 'Alt', 'Shift', 'Meta', 'OS']);

const KEY_ALIAS_MAP = {
  ' ': 'Space',
  ArrowUp: 'UP',
  ArrowDown: 'DOWN',
  ArrowLeft: 'LEFT',
  ArrowRight: 'RIGHT',
};

export function normalizeRecordedKey(rawKey, rawCode) {
  if (IGNORED_MODIFIER_KEYS.has(rawKey)) return null;
  // Without Num Lock the keypad sends Delete, Home, arrows: other keys to Windows.
  if (rawKey.length === 1 && rawCode && /^Numpad(?:\d|Multiply|Add|Subtract|Divide|Decimal)$/.test(rawCode)) return rawCode;
  if (KEY_ALIAS_MAP[rawKey]) return KEY_ALIAS_MAP[rawKey];
  if (rawKey.length === 1) return rawKey.toUpperCase();
  return rawKey;
}
