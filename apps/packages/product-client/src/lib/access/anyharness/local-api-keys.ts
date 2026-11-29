import type {
  AnyHarnessRequestOptions,
  CreateLocalApiKeyRequest,
  LocalApiKeySummary,
  LocalApiKeysResponse,
  SetLocalApiKeyEnabledRequest,
} from "@anyharness/sdk";
import { getAnyHarnessClient, type AnyHarnessClientConnection } from "@anyharness/sdk-react";

export function listLocalApiKeys(
  connection: AnyHarnessClientConnection,
  options?: AnyHarnessRequestOptions,
): Promise<LocalApiKeysResponse> {
  return getAnyHarnessClient(connection).agentAuth.listLocalApiKeys(options);
}

export function createLocalApiKey(
  connection: AnyHarnessClientConnection,
  input: CreateLocalApiKeyRequest,
  options?: AnyHarnessRequestOptions,
): Promise<LocalApiKeySummary> {
  return getAnyHarnessClient(connection).agentAuth.createLocalApiKey(input, options);
}

export function setLocalApiKeyEnabled(
  connection: AnyHarnessClientConnection,
  id: string,
  input: SetLocalApiKeyEnabledRequest,
  options?: AnyHarnessRequestOptions,
): Promise<LocalApiKeySummary> {
  return getAnyHarnessClient(connection).agentAuth.setLocalApiKeyEnabled(id, input, options);
}

export function removeLocalApiKey(
  connection: AnyHarnessClientConnection,
  id: string,
  options?: AnyHarnessRequestOptions,
): Promise<void> {
  return getAnyHarnessClient(connection).agentAuth.removeLocalApiKey(id, options);
}
