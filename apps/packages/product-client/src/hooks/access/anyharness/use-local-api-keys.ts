import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  resolveRuntimeCacheScopeKey,
  resolveRuntimeConnection,
  useAnyHarnessRuntimeContext,
} from "@anyharness/sdk-react";
import type { CreateLocalApiKeyRequest } from "@anyharness/sdk";
import {
  createLocalApiKey,
  listLocalApiKeys,
  removeLocalApiKey,
  setLocalApiKeyEnabled,
} from "#product/lib/access/anyharness/local-api-keys";

/**
 * OpenCode's built-in provider keys on a standalone desktop. Reads and writes
 * go to the local runtime only — never to the hosted credential vault — so a
 * local-only app can set up a provider without signing in.
 */
export function useLocalApiKeysAccess() {
  const runtime = useAnyHarnessRuntimeContext();
  const runtimeUrl = runtime.runtimeUrl?.trim() ?? "";
  const queryKey = [
    "anyharness",
    resolveRuntimeCacheScopeKey(runtime),
    runtimeUrl,
    "local-api-keys",
  ] as const;
  const queryClient = useQueryClient();

  const query = useQuery({
    queryKey,
    enabled: !!runtimeUrl,
    queryFn: ({ signal }) =>
      listLocalApiKeys(resolveRuntimeConnection(runtime), { signal }),
    staleTime: 15_000,
    retry: false,
    refetchOnWindowFocus: false,
    meta: { telemetryHandled: true },
  });

  const invalidate = () => queryClient.invalidateQueries({ queryKey });

  const create = useMutation({
    mutationFn: (input: CreateLocalApiKeyRequest) =>
      createLocalApiKey(resolveRuntimeConnection(runtime), input),
    onSettled: invalidate,
    retry: false,
    meta: { telemetryHandled: true },
  });

  const remove = useMutation({
    mutationFn: (id: string) => removeLocalApiKey(resolveRuntimeConnection(runtime), id),
    onSettled: invalidate,
    retry: false,
    meta: { telemetryHandled: true },
  });

  const setEnabled = useMutation({
    mutationFn: ({ id, enabled }: { id: string; enabled: boolean }) =>
      setLocalApiKeyEnabled(resolveRuntimeConnection(runtime), id, { enabled }),
    onSettled: invalidate,
    retry: false,
    meta: { telemetryHandled: true },
  });

  return {
    query,
    create,
    remove,
    setEnabled,
    queryKey,
    runtimeAvailable: !!runtimeUrl,
  };
}
