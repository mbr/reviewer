import { IS_WINDOWS } from "../../lib/platform";

/**
 * Quotes a path for a shell when it needs it: single quotes on POSIX shells; double quotes on
 * Windows, which cmd, PowerShell and Git Bash all read (a Windows path can't hold a `"`).
 */
export function shellQuote(path: string, posix: boolean = !IS_WINDOWS): string {
  if (/^[\w/.@+-]+$/.test(path)) return path;
  return posix ? `'${path.replaceAll("'", `'\\''`)}'` : `"${path}"`;
}
