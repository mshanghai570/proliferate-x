// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { SidebarAppVersionRow } from "#product/components/app/sidebar/SidebarAppVersionRow";
import {
  AUTH_GATE_LABELS,
  CONNECT_SERVER_LABELS,
} from "#product/copy/auth/auth-copy";
import { EXTENSION_MARKETPLACE_COPY } from "#product/copy/extensions/marketplace";

const versionState = vi.hoisted(() => ({ version: "1.2.3" }));

vi.mock("#product/hooks/access/tauri/app/use-app-version", () => ({
  useAppVersion: () => ({ data: versionState.version }),
}));

afterEach(() => {
  cleanup();
});

describe("Proliferate X brand copy", () => {
  it("names Proliferate X while restoring a session", () => {
    expect(AUTH_GATE_LABELS.loadingSubtext).toBe(
      "Proliferate X is restoring your account before opening the workspace.",
    );
  });

  it("names Proliferate X in self-hosted server copy", () => {
    expect(CONNECT_SERVER_LABELS.entryDescription).toBe(
      "Point this app at a self-hosted Proliferate X server.",
    );
    expect(CONNECT_SERVER_LABELS.inviteContext).toBe(
      "This invitation is hosted on a different Proliferate X server.",
    );
  });

  it("names Proliferate X in extension host copy", () => {
    expect(EXTENSION_MARKETPLACE_COPY.noHost).toContain("Proliferate X");
  });

  it("renders Proliferate X in the sidebar version footer", () => {
    render(<SidebarAppVersionRow />);
    expect(screen.getByText("Proliferate X v1.2.3")).toBeTruthy();
  });
});
