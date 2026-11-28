// @vitest-environment jsdom

import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { GeneralPane } from "#product/components/settings/panes/GeneralPane";
import { SETTINGS_EXPORT_COPY } from "#product/copy/settings/settings-export-copy";
import type {
  DesktopBridge,
  DesktopSettingsExportBridge,
} from "#product/host/desktop-bridge";
import {
  buildSettingsExport,
  serializeSettingsExport,
} from "#product/lib/domain/preferences/settings-export";
import {
  USER_PREFERENCE_DEFAULTS,
} from "#product/lib/domain/preferences/user/model";
import { showToast, toastError } from "#product/primitives/utils/show-toast";
import {
  resetChatDiffPreferencesForTests,
  useChatDiffPreferencesStore,
} from "#product/stores/chat/chat-diff-preferences-store";
import { useUserPreferencesStore } from "#product/stores/preferences/user-preferences-store";
import { renderWithProductHost } from "#product/test/product-host-test-utils";

// The editor probe is a desktop-only host call; the pane only needs a list.
vi.mock("#product/hooks/access/tauri/shell/use-available-editors", () => ({
  useAvailableEditors: () => ({ data: [] }),
}));

vi.mock("#product/primitives/utils/show-toast", () => ({
  showToast: vi.fn(),
  toastError: vi.fn(),
}));

function withSettingsExport(
  bridge: Partial<DesktopSettingsExportBridge>,
): DesktopBridge {
  return {
    settingsExport: {
      save: bridge.save ?? vi.fn(),
      open: bridge.open ?? vi.fn(),
    },
  } as unknown as DesktopBridge;
}

function renderPane(desktop: DesktopBridge | null = null) {
  return renderWithProductHost(<GeneralPane />, { desktop });
}

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  useUserPreferencesStore.setState(USER_PREFERENCE_DEFAULTS);
  resetChatDiffPreferencesForTests();
});

describe("GeneralPane session policy", () => {
  it("does not present the compatibility-only subagents flag as current Workspace authority", () => {
    renderPane();

    expect(screen.queryByText("Allow coding agents to spin up subagents")).toBeNull();
    expect(screen.queryByText(/saved delegation policy/i)).toBeNull();
    expect(screen.getByText("Allow cowork agents to create coding workspaces")).not.toBeNull();
  });
});

/**
 * The archive knobs are standing preferences, so they live where preferences
 * live. "Delete branch on archive" used to render on the Archived workspaces
 * page — a list of what was already archived is the one place a setting that
 * governs future archives is unfindable.
 */
describe("GeneralPane archiving preferences", () => {
  it("renders the Archiving group with the Delete branch on archive switch", () => {
    useUserPreferencesStore.setState({ deleteBranchOnArchive: true });

    renderPane();

    expect(screen.getByText("Archiving")).not.toBeNull();
    // Scoped to the Archiving section: the pane has other switches, and a
    // match on any of them would let this pass with the group deleted.
    const section = screen.getByText("Delete branch on archive").closest("section");
    expect(section).not.toBeNull();
    expect(section!.textContent).toContain("Archiving");
    expect(section!.querySelector("[role='switch']")?.getAttribute("aria-checked"))
      .toBe("true");
  });

  it("writes the preference through on toggle", () => {
    useUserPreferencesStore.setState({ deleteBranchOnArchive: false });

    renderPane();
    const label = screen.getByText("Delete branch on archive");
    const section = label.closest("section");
    expect(section).not.toBeNull();
    const toggle = section!.querySelector("[role='switch']");
    expect(toggle).not.toBeNull();

    fireEvent.click(toggle!);

    expect(useUserPreferencesStore.getState().deleteBranchOnArchive).toBe(true);
  });
});

describe("GeneralPane preferences file", () => {
  it("is not offered on hosts without the native file bridge", () => {
    renderPane();

    expect(screen.queryByText(SETTINGS_EXPORT_COPY.sectionTitle)).toBeNull();
  });

  it("exports portable preferences to a named JSON file", async () => {
    const save = vi.fn().mockResolvedValue({
      kind: "saved",
      fileName: "proliferate-x-preferences.json",
    });
    useUserPreferencesStore.setState({ uiFontSizeId: "large" });
    renderPane(withSettingsExport({ save }));

    fireEvent.click(screen.getByRole("button", { name: SETTINGS_EXPORT_COPY.exportAction }));

    await waitFor(() => expect(save).toHaveBeenCalledTimes(1));
    const input = save.mock.calls[0]![0] as { suggestedFileName: string; contents: string };
    expect(input.suggestedFileName).toBe("proliferate-x-preferences.json");
    const parsed = JSON.parse(input.contents);
    expect(parsed.schema).toBe("proliferate.desktop.preferences");
    expect(parsed.version).toBe(1);
    expect(parsed.userPreferences.uiFontSizeId).toBe("large");
    expect(parsed.userPreferences).not.toHaveProperty("reviewDefaultsByKind");
    expect(showToast).toHaveBeenCalledWith({
      weight: "status",
      message: SETTINGS_EXPORT_COPY.exported,
    });
  });

  it("imports a canonical file into the live preference stores", async () => {
    const contents = serializeSettingsExport(buildSettingsExport({
      preferences: { ...USER_PREFERENCE_DEFAULTS, colorMode: "light" },
      wrapLongLines: true,
      exportedAt: "2026-11-25T12:00:00.000Z",
    }));
    const open = vi.fn().mockResolvedValue({
      kind: "selected",
      file: { fileName: "preferences.json", contents },
    });
    renderPane(withSettingsExport({ open }));

    fireEvent.click(screen.getByRole("button", { name: SETTINGS_EXPORT_COPY.importAction }));

    await waitFor(() => {
      expect(useUserPreferencesStore.getState().colorMode).toBe("light");
      expect(useChatDiffPreferencesStore.getState().wrapLongLines).toBe(true);
    });
    expect(showToast).toHaveBeenCalledWith({
      weight: "status",
      message: SETTINGS_EXPORT_COPY.imported,
    });
  });

  it("reports an invalid file without touching preferences", async () => {
    const open = vi.fn().mockResolvedValue({
      kind: "selected",
      file: { fileName: "preferences.json", contents: "{not json" },
    });
    renderPane(withSettingsExport({ open }));

    fireEvent.click(screen.getByRole("button", { name: SETTINGS_EXPORT_COPY.importAction }));

    await waitFor(() => expect(toastError).toHaveBeenCalledWith({
      headline: "Preferences file failed",
      consequence: SETTINGS_EXPORT_COPY.errors.invalid_json,
    }));
    expect(useUserPreferencesStore.getState().colorMode).toBe("dark");
  });
});
