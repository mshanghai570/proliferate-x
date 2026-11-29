import type {
  AgentAuthStateDocument,
  ApplyAgentAuthStateResponse,
  CreateLocalApiKeyRequest,
  LocalApiKeySummary,
  LocalApiKeysResponse,
  NativeBridgeResponse,
  SetLocalApiKeyEnabledRequest,
} from "../types/agent-auth.js";
import type { AnyHarnessRequestOptions, AnyHarnessTransport } from "./core.js";

export class AgentAuthClient {
  constructor(private readonly transport: AnyHarnessTransport) {}

  async applyState(
    input: AgentAuthStateDocument,
    options?: AnyHarnessRequestOptions,
  ): Promise<ApplyAgentAuthStateResponse> {
    return this.transport.put<ApplyAgentAuthStateResponse>(
      "/v1/agent-auth/state",
      input,
      options,
    );
  }

  async clearState(options?: AnyHarnessRequestOptions): Promise<void> {
    await this.transport.delete("/v1/agent-auth/state", options);
  }

  /**
   * Runtime-local, encrypted OpenCode provider keys. These routes never touch
   * the managed vault and require runtime-owner (not workspace JWT) access.
   */
  async listLocalApiKeys(
    options?: AnyHarnessRequestOptions,
  ): Promise<LocalApiKeysResponse> {
    return this.transport.get<LocalApiKeysResponse>(
      "/v1/agent-auth/local-api-keys",
      options,
    );
  }

  async createLocalApiKey(
    input: CreateLocalApiKeyRequest,
    options?: AnyHarnessRequestOptions,
  ): Promise<LocalApiKeySummary> {
    return this.transport.post<LocalApiKeySummary>(
      "/v1/agent-auth/local-api-keys",
      input,
      options,
    );
  }

  async setLocalApiKeyEnabled(
    id: string,
    input: SetLocalApiKeyEnabledRequest,
    options?: AnyHarnessRequestOptions,
  ): Promise<LocalApiKeySummary> {
    return this.transport.patch<LocalApiKeySummary>(
      `/v1/agent-auth/local-api-keys/${encodeURIComponent(id)}`,
      input,
      options,
    );
  }

  async removeLocalApiKey(
    id: string,
    options?: AnyHarnessRequestOptions,
  ): Promise<void> {
    await this.transport.delete(
      `/v1/agent-auth/local-api-keys/${encodeURIComponent(id)}`,
      options,
    );
  }

  /** The native-migration bridge: harnesses still on the legacy flag. */
  async getNativeBridge(
    options?: AnyHarnessRequestOptions,
  ): Promise<NativeBridgeResponse> {
    return this.transport.get<NativeBridgeResponse>(
      "/v1/agent-auth/native-bridge",
      options,
    );
  }

  /**
   * The one-time prompt's dismiss-to-configure act: drop one harness's
   * legacy flag so its next launch follows the real convention.
   */
  async dismissNativeBridge(
    harnessKind: string,
    options?: AnyHarnessRequestOptions,
  ): Promise<void> {
    await this.transport.delete(
      `/v1/agent-auth/native-bridge/${encodeURIComponent(harnessKind)}`,
      options,
    );
  }
}
