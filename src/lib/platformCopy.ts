/** Names and descriptions of services provided by the desktop. */
import { IS_MAC, IS_WINDOWS, PLATFORM } from "./platform";

/** Where the repository menu opens a folder. */
export const FILE_MANAGER = {
  macos: "Finder",
  windows: "File Explorer",
  linux: "File Manager",
}[PLATFORM];

/** The credential store named beside a saved token. */
export const SECRET_STORE = {
  macos: "Keychain",
  windows: "Credential Manager",
  linux: "Secret Service",
}[PLATFORM];

/** Where Reviewer keeps a personal access token. */
export const SECRET_STORE_LONG = {
  macos: "the macOS Keychain",
  windows: "Windows Credential Manager",
  linux: "your desktop keyring via Secret Service",
}[PLATFORM];

/** Where local-only data lives. */
export const THIS_COMPUTER = IS_MAC ? "this Mac" : "this computer";

/** The account allowed to connect to the MCP server. */
export const OS_USER = {
  macos: "your macOS user",
  windows: "your Windows user",
  linux: "your Linux user",
}[PLATFORM];

/** Where to add the MCP client configuration. */
export const CODEX_CONFIG = IS_WINDOWS ? "%USERPROFILE%\\.codex\\config.toml" : "~/.codex/config.toml";

/** How Reviewer obtained the search path in Settings. */
export const PATH_SOURCE = {
  macos: "from your shell",
  windows: "from Windows",
  linux: "from your environment",
}[PLATFORM];

/** The Windows installer closes every running `reviewer.exe`, agents' `--mcp` bridges included. */
export const UPDATE_ASIDE = IS_WINDOWS
  ? " Coding agents connected to Reviewer lose the connection: reconnect them afterwards."
  : "";
