export interface SaveSettingsExportInput {
  suggestedFileName: string;
  contents: string;
}

export interface SettingsExportFile {
  fileName: string;
  contents: string;
}

export type SettingsExportUnavailableReason =
  | "native_host_required"
  | "dialog_failed"
  | "read_failed"
  | "write_failed"
  | "invalid_utf8"
  | "too_large";

export type SaveSettingsExportResult =
  | { kind: "saved"; fileName: string }
  | { kind: "cancelled" }
  | { kind: "unavailable"; reason: SettingsExportUnavailableReason };

export type OpenSettingsExportResult =
  | { kind: "selected"; file: SettingsExportFile }
  | { kind: "cancelled" }
  | { kind: "unavailable"; reason: SettingsExportUnavailableReason };

export interface DesktopSettingsExportBridge {
  save(input: SaveSettingsExportInput): Promise<SaveSettingsExportResult>;
  open(): Promise<OpenSettingsExportResult>;
}
