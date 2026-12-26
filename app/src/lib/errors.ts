/** Shared error formatting and optional-string normalization helpers. */

export function formatErrorMessage(caughtError: unknown): string {
  return caughtError instanceof Error
    ? caughtError.message
    : String(caughtError);
}

export function trimOptional(value: string): string | null {
  const trimmed = value.trim();
  return trimmed.length > 0 ? trimmed : null;
}
