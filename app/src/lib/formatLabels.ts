/** Converts snake_case or dot-delimited identifiers into readable Title Case labels. */
export function humanizeIdentifier(identifier: string): string {
  return identifier
    .replaceAll(".", " ")
    .replaceAll("_", " ")
    .split(" ")
    .map((part) =>
      part.length > 0 ? `${part.charAt(0).toUpperCase()}${part.slice(1)}` : "",
    )
    .join(" ");
}
