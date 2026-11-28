import { invoke } from "@tauri-apps/api/core";

import type {
  OpenSettingsExportResult,
  SaveSettingsExportInput,
  SaveSettingsExportResult,
  SettingsExportUnavailableReason,
} from "@proliferate/product-client/host/desktop-bridge";

import { isTauriRuntimeAvailable } from "./connect-server";

interface NativeSettingsExportFile {
  fileName: string;
  contents: string;
}

const ERROR_REASONS: Record<string, SettingsExportUnavailableReason> = {
  SETTINGS_EXPORT_DIALOG_FAILED: "dialog_failed",
  SETTINGS_EXPORT_READ_FAILED: "read_failed",
  SETTINGS_EXPORT_WRITE_FAILED: "write_failed",
  SETTINGS_EXPORT_INVALID_UTF8: "invalid_utf8",
  SETTINGS_EXPORT_TOO_LARGE: "too_large",
};

function reasonFromError(
  error: unknown,
  fallback: SettingsExportUnavailableReason,
): SettingsExportUnavailableReason {
  const code = error instanceof Error ? error.message : String(error);
  return ERROR_REASONS[code] ?? fallback;
}

export async function saveSettingsExport(
  input: SaveSettingsExportInput,
): Promise<SaveSettingsExportResult> {
  if (!isTauriRuntimeAvailable()) {
    return { kind: "unavailable", reason: "native_host_required" };
  }

  try {
    const fileName = await invoke<string | null>("save_settings_export", {
      suggestedFileName: input.suggestedFileName,
      contents: input.contents,
    });
    return fileName ? { kind: "saved", fileName } : { kind: "cancelled" };
  } catch (error) {
    return {
      kind: "unavailable",
      reason: reasonFromError(error, "write_failed"),
    };
  }
}

export async function openSettingsExport(): Promise<OpenSettingsExportResult> {
  if (!isTauriRuntimeAvailable()) {
    return { kind: "unavailable", reason: "native_host_required" };
  }

  try {
    const file = await invoke<NativeSettingsExportFile | null>("open_settings_export");
    return file
      ? {
          kind: "selected",
          file: { fileName: file.fileName, contents: file.contents },
        }
      : { kind: "cancelled" };
  } catch (error) {
    return {
      kind: "unavailable",
      reason: reasonFromError(error, "read_failed"),
    };
  }
}
