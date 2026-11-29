// @vitest-environment jsdom

import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { HarnessAuthEditorApi } from "#product/hooks/agents/workflows/use-harness-auth-editor";
import { HarnessProvidersSection } from "./HarnessProvidersSection";

const mocks = vi.hoisted(() => ({
  createKey: vi.fn(),
  revokeKey: vi.fn(),
  localCreate: vi.fn(),
  localRemove: vi.fn(),
  localAccess: null as unknown,
}));

vi.mock("@proliferate/cloud-sdk-react", () => ({
  useCreateAgentApiKey: () => ({ mutate: mocks.createKey, isPending: false }),
  useCreateAgentProviderConfig: () => ({ mutate: vi.fn(), isPending: false }),
  useRevokeAgentApiKey: () => ({ mutate: mocks.revokeKey }),
}));

vi.mock("#product/hooks/access/anyharness/use-local-api-keys", () => ({
  useLocalApiKeysAccess: () => mocks.localAccess,
}));

vi.mock("#product/config/provider-logos.generated", () => ({
  PROVIDER_LOGO_URLS: {},
}));

// The provider-picker chunk carries a 170+-mark asset map: stub a deliberate
// delay so the test can observe the trigger's pending window rather than
// racing a same-tick module-cache resolution.
interface TestPickerProps {
  onSubmit: (provider: {
    id: string;
    displayName: string;
    envVarNames: readonly string[];
  }, value: string) => void;
  onRemove: (providerId: string, envVarName: string | null) => void;
}

const testProvider = {
  id: "anthropic",
  displayName: "Anthropic",
  envVarNames: ["ANTHROPIC_API_KEY"],
};

vi.mock(
  "#product/components/settings/panes/agents/harness/ProviderPickerModal",
  () =>
    new Promise((resolve) => {
      setTimeout(
        () =>
          resolve({
            ProviderPickerModal: ({ onSubmit, onRemove }: TestPickerProps) => (
              <div data-testid="provider-picker-modal">
                <button type="button" onClick={() => onSubmit(testProvider, "sk-test")}>
                  save key
                </button>
                <button type="button" onClick={() => onRemove("anthropic", "ANTHROPIC_API_KEY")}>
                  remove key
                </button>
              </div>
            ),
          }),
        50,
      );
    }),
);

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
  mocks.localAccess = null;
});

function makeEditor(overrides: Partial<HarnessAuthEditorApi> = {}): HarnessAuthEditorApi {
  return {
    authReady: true,
    capabilitiesQuery: {} as never,
    enrollmentQuery: {} as never,
    selectionsQuery: { isFetching: false, refetch: vi.fn() } as never,
    apiKeysQuery: { isFetching: false, data: [], refetch: vi.fn() } as never,
    deliveryPending: false,
    gatewayLocked: false,
    harnessDisallowed: false,
    gatewayDisallowed: false,
    apiKeyDisallowed: false,
    nativeDisallowed: false,
    multiSource: false,
    busy: false,
    editorState: { rows: [] } as never,
    native: false,
    addBoundApiKey: vi.fn(),
    handleRemoveRow: vi.fn(),
    ...overrides,
  } as unknown as HarnessAuthEditorApi;
}

describe("HarnessProvidersSection", () => {
  it("shows a pending trigger instead of letting the modal pop in blank late", async () => {
    render(<HarnessProvidersSection editor={makeEditor()} />);

    const trigger = screen.getByRole("button", { name: /configure/i }) as HTMLButtonElement;
    expect(trigger.disabled).toBe(false);

    fireEvent.click(trigger);

    // Class B: the trigger itself carries the wait, never a blank modal pop.
    expect(trigger.disabled).toBe(true);
    expect(screen.queryByTestId("provider-picker-modal")).toBeNull();

    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 60));
    });

    expect(await screen.findByTestId("provider-picker-modal")).not.toBeNull();
    expect(trigger.disabled).toBe(false);
  });

  it("resets the trigger and surfaces an error when the chunk import rejects", async () => {
    vi.resetModules();
    vi.doMock(
      "#product/components/settings/panes/agents/harness/ProviderPickerModal",
      () =>
        new Promise((_resolve, reject) => {
          setTimeout(() => reject(new Error("chunk load failed")), 20);
        }),
    );
    const { HarnessProvidersSection: SectionWithRejectingImport } = await import(
      "./HarnessProvidersSection"
    );

    render(<SectionWithRejectingImport editor={makeEditor()} />);

    const trigger = screen.getByRole("button", { name: /configure/i }) as HTMLButtonElement;
    fireEvent.click(trigger);
    expect(trigger.disabled).toBe(true);

    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 30));
    });

    // The button must reset so a retry is possible, and the modal must never
    // have appeared.
    expect(trigger.disabled).toBe(false);
    expect(screen.queryByTestId("provider-picker-modal")).toBeNull();
    expect(screen.getByRole("alert")).not.toBeNull();
  });

  it("saves and removes built-in keys through the local runtime vault when signed out", async () => {
    // The previous test's rejected chunk import is module-scoped; restore the
    // standard picker mock before exercising the real save/remove wiring.
    vi.resetModules();
    vi.doMock(
      "#product/components/settings/panes/agents/harness/ProviderPickerModal",
      () =>
        new Promise((resolve) => {
          setTimeout(
            () =>
              resolve({
                ProviderPickerModal: ({ onSubmit, onRemove }: TestPickerProps) => (
                  <div data-testid="provider-picker-modal">
                    <button type="button" onClick={() => onSubmit(testProvider, "sk-test")}>
                      save key
                    </button>
                    <button type="button" onClick={() => onRemove("anthropic", "ANTHROPIC_API_KEY")}>
                      remove key
                    </button>
                  </div>
                ),
              }),
            50,
          );
        }),
    );
    const { HarnessProvidersSection: LocalSection } = await import("./HarnessProvidersSection");
    mocks.localAccess = {
      query: {
        data: {
          keys: [{
            id: "key-1",
            providerId: "anthropic",
            envVarName: "ANTHROPIC_API_KEY",
            enabled: true,
            redactedHint: "••••1234",
          }],
          encryptionAvailable: true,
          managedAuthActive: false,
        },
        isFetching: false,
        isError: false,
        refetch: vi.fn(),
      },
      create: { mutate: mocks.localCreate, isPending: false },
      remove: { mutate: mocks.localRemove, isPending: false },
      setEnabled: { mutate: vi.fn(), isPending: false },
      queryKey: [],
      runtimeAvailable: true,
    };

    render(
      <LocalSection
        editor={makeEditor({ surface: "local", authReady: false })}
      />,
    );
    expect(screen.getByText("1 configured")).not.toBeNull();

    fireEvent.click(screen.getByRole("button", { name: /configure/i }));
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 60));
    });
    const modal = await screen.findByTestId("provider-picker-modal");
    fireEvent.click(screen.getByRole("button", { name: "save key" }));
    fireEvent.click(within(modal).getByRole("button", { name: "remove key" }));

    expect(mocks.localCreate).toHaveBeenCalledWith(
      {
        providerId: "anthropic",
        envVarName: "ANTHROPIC_API_KEY",
        value: "sk-test",
      },
      expect.any(Object),
    );
    expect(mocks.localRemove).toHaveBeenCalledWith("key-1", expect.any(Object));
    expect(mocks.createKey).not.toHaveBeenCalled();
    expect(mocks.revokeKey).not.toHaveBeenCalled();
  });
});
