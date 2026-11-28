import { describe, expect, it } from "vitest";

import {
  buildSettingsExport,
  parseSettingsExport,
  serializeSettingsExport,
  SETTINGS_EXPORT_MAX_BYTES,
  SETTINGS_EXPORT_SCHEMA,
  SETTINGS_EXPORT_VERSION,
} from "#product/lib/domain/preferences/settings-export";
import {
  USER_PREFERENCE_DEFAULTS,
  type UserPreferences,
} from "#product/lib/domain/preferences/user/model";

const EXPORTED_AT = "2026-11-25T12:00:00.000Z";

function canonicalExport() {
  return buildSettingsExport({
    preferences: USER_PREFERENCE_DEFAULTS,
    wrapLongLines: true,
    exportedAt: EXPORTED_AT,
  });
}

describe("settings export", () => {
  it("round-trips a canonical v1 envelope", () => {
    const serialized = serializeSettingsExport(canonicalExport());
    expect(parseSettingsExport(serialized)).toEqual({
      ok: true,
      value: canonicalExport(),
    });
  });

  it("carries only canonical portable preferences and never excluded state", () => {
    const value = buildSettingsExport({
      preferences: {
        ...USER_PREFERENCE_DEFAULTS,
        uiFontSizeId: "large",
        autoUpdateEnabled: false,
        reviewDefaultsByKind: { plan: "private-review-default", code: null },
        acknowledgedReleaseVersion: "private-release",
        cachedInstalledRelease: "private-install",
      } as unknown as UserPreferences,
      wrapLongLines: true,
      exportedAt: EXPORTED_AT,
    });
    const serialized = serializeSettingsExport(value);

    expect(value.userPreferences.uiFontSizeId).toBe("large");
    expect(value.userPreferences.autoUpdateEnabled).toBe(false);
    expect(serialized).not.toContain("private-review-default");
    expect(serialized).not.toContain("private-release");
    expect(serialized).not.toContain("private-install");
    expect(Object.keys(value)).toEqual([
      "schema",
      "version",
      "exportedAt",
      "userPreferences",
      "chatDiffPreferences",
    ]);
    expect(Object.keys(value.userPreferences)).not.toContain("reviewDefaultsByKind");
    expect(Object.keys(value.userPreferences)).not.toContain("acknowledgedReleaseVersion");
    expect(Object.keys(value.userPreferences)).not.toContain("cachedInstalledRelease");
  });

  it("rejects unknown root keys, schema, and version", () => {
    const base = canonicalExport() as unknown as Record<string, unknown>;

    expect(parseSettingsExport(JSON.stringify({ ...base, extra: true }))).toEqual({
      ok: false,
      reason: "invalid_shape",
    });
    expect(parseSettingsExport(JSON.stringify({ ...base, schema: "other.schema" }))).toEqual({
      ok: false,
      reason: "unsupported_schema",
    });
    expect(parseSettingsExport(JSON.stringify({ ...base, version: 2 }))).toEqual({
      ok: false,
      reason: "unsupported_version",
    });
  });

  it("rejects credential-bearing preference keys and values", () => {
    const withCredentialKey = canonicalExport() as unknown as {
      userPreferences: Record<string, unknown>;
    };
    withCredentialKey.userPreferences.defaultChatModelIdByAgentKind = {
      apiKey: "not-a-real-key",
    };

    const withCredentialValue = canonicalExport() as unknown as {
      userPreferences: Record<string, unknown>;
    };
    withCredentialValue.userPreferences.defaultChatAgentKind = "sk-abcdefgh1234";

    expect(parseSettingsExport(JSON.stringify(withCredentialKey))).toEqual({
      ok: false,
      reason: "invalid_preferences",
    });
    expect(parseSettingsExport(JSON.stringify(withCredentialValue))).toEqual({
      ok: false,
      reason: "invalid_preferences",
    });
  });

  it("rejects oversized and malformed files before trusting their contents", () => {
    expect(parseSettingsExport("x".repeat(SETTINGS_EXPORT_MAX_BYTES + 1))).toEqual({
      ok: false,
      reason: "too_large",
    });
    expect(parseSettingsExport("{not json")).toEqual({
      ok: false,
      reason: "invalid_json",
    });
  });

  it("keeps its identity stamp stable", () => {
    expect(SETTINGS_EXPORT_SCHEMA).toBe("proliferate.desktop.preferences");
    expect(SETTINGS_EXPORT_VERSION).toBe(1);
  });
});
