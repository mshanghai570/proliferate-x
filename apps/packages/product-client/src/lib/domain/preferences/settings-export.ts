import { COLOR_MODES } from "#product/config/theme";
import { APPEARANCE_SIZE_IDS, WINDOW_ZOOM_IDS } from "#product/lib/domain/preferences/appearance";
import { sanitizeFontFamilyPreference } from "#product/lib/domain/preferences/font-family";
import { selectPersistedUserPreferencesSlice } from "#product/lib/domain/preferences/persisted-metadata";
import { sanitizeImportedThemePreference } from "#product/lib/domain/preferences/vscode-theme";
import { migrateUserPreferences } from "#product/lib/domain/preferences/user/migration";
import type {
  BranchPrefixType,
  DefaultNewWorkspaceMode,
  UserPreferences,
} from "#product/lib/domain/preferences/user/model";
import { isValidWorktreeAutoDeleteLimit } from "#product/lib/domain/preferences/user/worktree-auto-delete";
import type { LegacyUserPreferencesInput } from "#product/lib/domain/preferences/user/persisted-keys";

export const SETTINGS_EXPORT_SCHEMA = "proliferate.desktop.preferences" as const;
export const SETTINGS_EXPORT_VERSION = 1 as const;
export const SETTINGS_EXPORT_MAX_BYTES = 256 * 1024;

/**
 * Portable preference keys only. Release cache state, review prompts, persisted
 * metadata, repository paths, workspace state, provider profiles, and every
 * secret-bearing family are intentionally absent.
 */
const PORTABLE_USER_PREFERENCE_KEYS = [
  "themePreset",
  "colorMode",
  "importedTheme",
  "uiFontFamily",
  "codeFontFamily",
  "uiFontSizeId",
  "readableCodeFontSizeId",
  "windowZoomId",
  "defaultChatAgentKind",
  "defaultChatModelIdByAgentKind",
  "defaultLiveSessionControlValuesByAgentKind",
  "defaultOpenInTargetId",
  "branchPrefixType",
  "defaultNewWorkspaceMode",
  "turnEndSoundEnabled",
  "turnEndSoundId",
  "transparentChromeEnabled",
  "subagentsEnabled",
  "coworkWorkspaceDelegationEnabled",
  "worktreeAutoDeleteLimit",
  "pasteAttachmentsEnabled",
  "deleteBranchOnArchive",
  "autoUpdateEnabled",
] as const satisfies readonly (keyof UserPreferences)[];

export type PortableUserPreferences = Pick<
  UserPreferences,
  (typeof PORTABLE_USER_PREFERENCE_KEYS)[number]
>;

export interface SettingsExportV1 {
  schema: typeof SETTINGS_EXPORT_SCHEMA;
  version: typeof SETTINGS_EXPORT_VERSION;
  exportedAt: string;
  userPreferences: PortableUserPreferences;
  chatDiffPreferences: { wrapLongLines: boolean };
}

export type SettingsExportInvalidReason =
  | "too_large"
  | "invalid_json"
  | "unsupported_schema"
  | "unsupported_version"
  | "invalid_shape"
  | "invalid_preferences"
  | "invalid_chat_diff_preferences";

export type SettingsExportParseResult =
  | { ok: true; value: SettingsExportV1 }
  | { ok: false; reason: SettingsExportInvalidReason };

const ROOT_KEYS = [
  "schema",
  "version",
  "exportedAt",
  "userPreferences",
  "chatDiffPreferences",
] as const;

const CHAT_DIFF_KEYS = ["wrapLongLines"] as const;
const MAX_MAP_ENTRIES = 64;
const MAX_ID_LENGTH = 128;
const MAX_VALUE_LENGTH = 256;

const CREDENTIAL_KEY_PATTERN =
  /(^key$|api[-_]?key|private[-_]?key|access[-_]?token|refresh[-_]?token|token|secret|password|credential|authorization|auth|cookie|env|endpoint|url)/i;
const CREDENTIAL_VALUE_PATTERN =
  /(-----BEGIN|Bearer\s+|sk-[a-z0-9_-]{8,}|gh[pousr]_|github_pat_|AKIA[0-9A-Z]{16})/i;

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function hasExactKeys(value: Record<string, unknown>, keys: readonly string[]): boolean {
  return Object.keys(value).length === keys.length
    && keys.every((key) => Object.prototype.hasOwnProperty.call(value, key));
}

function isBoundedKey(value: string): boolean {
  return value.length > 0
    && value.length <= MAX_ID_LENGTH
    && value === value.trim()
    && !CREDENTIAL_KEY_PATTERN.test(value);
}

function isBoundedValue(value: unknown): value is string {
  return typeof value === "string"
    && value.length > 0
    && value.length <= MAX_VALUE_LENGTH
    && value === value.trim()
    && !CREDENTIAL_VALUE_PATTERN.test(value);
}

function isOptionalBoundedValue(value: unknown): value is string {
  return value === "" || isBoundedValue(value);
}

function isStringMap(value: unknown): value is Record<string, string> {
  if (!isObject(value) || Object.keys(value).length > MAX_MAP_ENTRIES) {
    return false;
  }
  return Object.entries(value).every(([key, entry]) => (
    isBoundedKey(key) && isBoundedValue(entry)
  ));
}

function isLiveSessionControlMap(value: unknown): boolean {
  if (!isObject(value) || Object.keys(value).length > MAX_MAP_ENTRIES) {
    return false;
  }
  return Object.entries(value).every(([agentKind, controls]) => (
    isBoundedKey(agentKind) && isStringMap(controls)
  ));
}

function isPortableUserPreferences(value: unknown): value is PortableUserPreferences {
  if (!isObject(value) || !hasExactKeys(value, PORTABLE_USER_PREFERENCE_KEYS)) {
    return false;
  }

  if (value.themePreset !== "mono") return false;
  if (!COLOR_MODES.includes(value.colorMode as (typeof COLOR_MODES)[number])) return false;
  const importedTheme = sanitizeImportedThemePreference(value.importedTheme);
  if (
    importedTheme === null
      ? value.importedTheme !== null
      : JSON.stringify(importedTheme) !== JSON.stringify(value.importedTheme)
  ) {
    return false;
  }
  if (
    sanitizeFontFamilyPreference(value.uiFontFamily) !== value.uiFontFamily
    || sanitizeFontFamilyPreference(value.codeFontFamily) !== value.codeFontFamily
  ) {
    return false;
  }
  if (!APPEARANCE_SIZE_IDS.includes(value.uiFontSizeId as (typeof APPEARANCE_SIZE_IDS)[number])) return false;
  if (!APPEARANCE_SIZE_IDS.includes(value.readableCodeFontSizeId as (typeof APPEARANCE_SIZE_IDS)[number])) return false;
  if (!WINDOW_ZOOM_IDS.includes(value.windowZoomId as (typeof WINDOW_ZOOM_IDS)[number])) return false;
  if (!isOptionalBoundedValue(value.defaultChatAgentKind)) return false;
  if (!isStringMap(value.defaultChatModelIdByAgentKind)) return false;
  if (!isLiveSessionControlMap(value.defaultLiveSessionControlValuesByAgentKind)) return false;
  if (!isBoundedValue(value.defaultOpenInTargetId)) return false;
  if (!["none", "proliferate", "github_username"].includes(value.branchPrefixType as BranchPrefixType)) return false;
  if (!["worktree", "local"].includes(value.defaultNewWorkspaceMode as DefaultNewWorkspaceMode)) return false;
  if (typeof value.turnEndSoundEnabled !== "boolean") return false;
  if (value.turnEndSoundId !== "ding") return false;
  if (typeof value.transparentChromeEnabled !== "boolean") return false;
  if (typeof value.subagentsEnabled !== "boolean") return false;
  if (typeof value.coworkWorkspaceDelegationEnabled !== "boolean") return false;
  if (!isValidWorktreeAutoDeleteLimit(value.worktreeAutoDeleteLimit)) return false;
  if (typeof value.pasteAttachmentsEnabled !== "boolean") return false;
  if (typeof value.deleteBranchOnArchive !== "boolean") return false;
  if (typeof value.autoUpdateEnabled !== "boolean") return false;

  // Migration is the canonical normalizer. A canonical v1 file must survive it
  // unchanged; otherwise the file carried a legacy or silently-repaired value.
  return !migrateUserPreferences(value as LegacyUserPreferencesInput).changed;
}

export function buildSettingsExport(input: {
  preferences: UserPreferences;
  wrapLongLines: boolean;
  exportedAt?: string;
}): SettingsExportV1 {
  const persisted = selectPersistedUserPreferencesSlice(input.preferences);
  const userPreferences = Object.fromEntries(
    PORTABLE_USER_PREFERENCE_KEYS.map((key) => [key, persisted[key]]),
  ) as PortableUserPreferences;

  return {
    schema: SETTINGS_EXPORT_SCHEMA,
    version: SETTINGS_EXPORT_VERSION,
    exportedAt: input.exportedAt ?? new Date().toISOString(),
    userPreferences,
    chatDiffPreferences: { wrapLongLines: input.wrapLongLines },
  };
}

export function serializeSettingsExport(value: SettingsExportV1): string {
  return `${JSON.stringify(value, null, 2)}\n`;
}

export function parseSettingsExport(text: string): SettingsExportParseResult {
  if (new TextEncoder().encode(text).byteLength > SETTINGS_EXPORT_MAX_BYTES) {
    return { ok: false, reason: "too_large" };
  }

  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return { ok: false, reason: "invalid_json" };
  }

  if (!isObject(parsed) || !hasExactKeys(parsed, ROOT_KEYS)) {
    return { ok: false, reason: "invalid_shape" };
  }
  if (parsed.schema !== SETTINGS_EXPORT_SCHEMA) {
    return { ok: false, reason: "unsupported_schema" };
  }
  if (parsed.version !== SETTINGS_EXPORT_VERSION) {
    return { ok: false, reason: "unsupported_version" };
  }
  if (
    typeof parsed.exportedAt !== "string"
    || parsed.exportedAt.length === 0
    || parsed.exportedAt.length > 64
    || !Number.isFinite(Date.parse(parsed.exportedAt))
  ) {
    return { ok: false, reason: "invalid_shape" };
  }
  if (!isPortableUserPreferences(parsed.userPreferences)) {
    return { ok: false, reason: "invalid_preferences" };
  }
  if (
    !isObject(parsed.chatDiffPreferences)
    || !hasExactKeys(parsed.chatDiffPreferences, CHAT_DIFF_KEYS)
    || typeof parsed.chatDiffPreferences.wrapLongLines !== "boolean"
  ) {
    return { ok: false, reason: "invalid_chat_diff_preferences" };
  }

  return {
    ok: true,
    value: {
      schema: SETTINGS_EXPORT_SCHEMA,
      version: SETTINGS_EXPORT_VERSION,
      exportedAt: parsed.exportedAt,
      userPreferences: parsed.userPreferences,
      chatDiffPreferences: { wrapLongLines: parsed.chatDiffPreferences.wrapLongLines },
    },
  };
}
