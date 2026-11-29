import { describe, expect, it } from "vitest";

import type { AnyHarnessTransport } from "./core.js";
import { AgentAuthClient } from "./agent-auth.js";

describe("AgentAuthClient.clearState", () => {
  it("deletes the persisted route state", async () => {
    const calls: string[] = [];
    const transport = {
      delete: async (path: string) => {
        calls.push(path);
      },
    } as unknown as AnyHarnessTransport;
    const client = new AgentAuthClient(transport);

    await client.clearState();

    expect(calls).toEqual(["/v1/agent-auth/state"]);
  });
});

describe("AgentAuthClient local provider keys", () => {
  it("uses only the runtime-local routes", async () => {
    const calls: string[] = [];
    const transport = {
      get: async (path: string) => {
        calls.push(`GET ${path}`);
        return { keys: [], encryptionAvailable: true, managedAuthActive: false };
      },
      post: async (path: string) => {
        calls.push(`POST ${path}`);
        return {
          id: "key-1",
          providerId: "anthropic",
          envVarName: "ANTHROPIC_API_KEY",
          enabled: true,
          redactedHint: "••••1234",
        };
      },
      patch: async (path: string) => {
        calls.push(`PATCH ${path}`);
        return {};
      },
      delete: async (path: string) => {
        calls.push(`DELETE ${path}`);
      },
    } as unknown as AnyHarnessTransport;
    const client = new AgentAuthClient(transport);

    await client.listLocalApiKeys();
    await client.createLocalApiKey({
      providerId: "anthropic",
      envVarName: "ANTHROPIC_API_KEY",
      value: "sk-test",
    });
    await client.setLocalApiKeyEnabled("key/1", { enabled: false });
    await client.removeLocalApiKey("key/1");

    expect(calls).toEqual([
      "GET /v1/agent-auth/local-api-keys",
      "POST /v1/agent-auth/local-api-keys",
      "PATCH /v1/agent-auth/local-api-keys/key%2F1",
      "DELETE /v1/agent-auth/local-api-keys/key%2F1",
    ]);
  });
});
