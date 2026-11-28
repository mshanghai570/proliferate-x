import { useCallback, useMemo, useState } from "react";
import { useNavigate } from "react-router-dom";
import { MainSidebarPageShell } from "#product/components/workspace/shell/screen/MainSidebarPageShell";
import { APP_ROUTES } from "#product/config/app-routes";
import {
  useAnyHarnessWorkspaceContext,
  useCreateSessionMutation,
  usePromptSessionTextMutation,
  useWorkspaceAgentsQuery,
} from "@anyharness/sdk-react";
import type { CreateSessionRequest } from "@anyharness/sdk";
import { Button } from "#product/primitives/Button";
import { Checkbox } from "#product/primitives/Checkbox";
import { Textarea } from "#product/primitives/Textarea";
import { Badge } from "#product/primitives/Badge";
import { Spinner } from "#product/primitives/Spinner";
import { useToastStore } from "#product/stores/toast/toast-store";

/**
 * Parallel Agents: pick two or more installed, ready agents, give each one its
 * own task, and start them all at once in the current workspace.
 *
 * One session per agent. The task is handed to the agent twice on purpose:
 * `systemPromptAppend` gives it standing context, and the first prompt is what
 * actually starts the turn (creating a session alone does not run anything).
 */
export function ParallelAgentsPage() {
  const { workspaceId } = useAnyHarnessWorkspaceContext();
  const navigate = useNavigate();
  const showToast = useToastStore((state) => state.show);

  const agentsQuery = useWorkspaceAgentsQuery({ workspaceId });
  const createSession = useCreateSessionMutation({ workspaceId });
  const promptSession = usePromptSessionTextMutation({ workspaceId });

  const [selectedAgentKinds, setSelectedAgentKinds] = useState<Set<string>>(new Set());
  const [tasks, setTasks] = useState<Record<string, string>>({});
  const [launching, setLaunching] = useState(false);
  const [launchedSessionIds, setLaunchedSessionIds] = useState<string[]>([]);

  // Only an installed, ready agent can run a session, and readiness is
  // route-aware on this runtime — trusting `installState` alone would offer a
  // launch that fails closed at adapter start.
  const readyAgents = useMemo(
    () =>
      (agentsQuery.data ?? []).filter(
        (agent) => agent.installState === "installed" && agent.readiness === "ready",
      ),
    [agentsQuery.data],
  );

  const isAgentSelected = (kind: string) => selectedAgentKinds.has(kind);

  const toggleAgent = (kind: string) => {
    setSelectedAgentKinds((previous) => {
      const next = new Set(previous);
      if (next.has(kind)) {
        next.delete(kind);
        setTasks((current) => {
          const remaining = { ...current };
          delete remaining[kind];
          return remaining;
        });
      } else {
        next.add(kind);
      }
      return next;
    });
  };

  const updateTask = (kind: string, value: string) => {
    setTasks((previous) => ({ ...previous, [kind]: value }));
  };

  const selectedCount = selectedAgentKinds.size;
  const allTasksFilled =
    selectedCount >= 2
    && Array.from(selectedAgentKinds).every((kind) => Boolean(tasks[kind]?.trim()));
  const canLaunch = selectedCount >= 2 && allTasksFilled && !launching;

  const handleLaunch = useCallback(async () => {
    if (!workspaceId || !canLaunch) {
      return;
    }
    setLaunching(true);
    try {
      const kinds = Array.from(selectedAgentKinds);
      // One agent failing must not cancel its siblings: each pair (create →
      // prompt) settles on its own, and the successes are still reported.
      const outcomes = await Promise.allSettled(
        kinds.map(async (kind) => {
          const task = tasks[kind]?.trim() ?? "";
          const request: CreateSessionRequest = {
            workspaceId,
            agentKind: kind,
            systemPromptAppend: [`Task: ${task}`],
          };
          const session = await createSession.mutateAsync(request);
          await promptSession.mutateAsync({ sessionId: session.id, text: task });
          return session.id;
        }),
      );

      const sessionIds = outcomes.flatMap((outcome) =>
        outcome.status === "fulfilled" ? [outcome.value] : [],
      );
      const failures = outcomes.length - sessionIds.length;
      setLaunchedSessionIds(sessionIds);

      if (failures > 0) {
        showToast(
          failures === outcomes.length
            ? "Could not launch the parallel agents."
            : `Launched ${sessionIds.length} of ${outcomes.length} agents. ${failures} failed to start.`,
          "error",
        );
      }
    } catch {
      showToast("Failed to launch parallel agents", "error");
    } finally {
      setLaunching(false);
    }
  }, [
    workspaceId,
    canLaunch,
    createSession,
    promptSession,
    selectedAgentKinds,
    tasks,
    showToast,
  ]);

  if (agentsQuery.isLoading) {
    return (
      <MainSidebarPageShell>
        <div className="flex h-full items-center justify-center gap-3 p-6">
          <Spinner className="icon-paired" />
          <span className="text-ui text-muted-foreground">Loading agents…</span>
        </div>
      </MainSidebarPageShell>
    );
  }

  if (!workspaceId) {
    return (
      <MainSidebarPageShell>
        <div className="flex h-full flex-col items-center justify-center p-6 text-center">
          <h2 className="text-ui font-medium text-foreground">No workspace selected</h2>
          <p className="mt-2 text-ui-sm text-muted-foreground">
            Open a workspace to use Parallel Agents mode.
          </p>
        </div>
      </MainSidebarPageShell>
    );
  }

  return (
    <MainSidebarPageShell>
      <div className="flex h-full flex-col overflow-hidden">
        <header className="flex shrink-0 items-center justify-between border-b border-border px-4 py-3">
          <div>
            <h1 className="text-ui font-medium text-foreground">Parallel Agents</h1>
            <p className="mt-1 text-ui-sm text-muted-foreground">
              Run two or more installed agents concurrently, each on its own task.
            </p>
          </div>
          <div className="flex items-center gap-2">
            <span className="text-ui-sm text-muted-foreground">{selectedCount} selected</span>
            <Button disabled={!canLaunch} loading={launching} onClick={() => void handleLaunch()}>
              Launch {selectedCount || ""} agents
            </Button>
          </div>
        </header>

        <div className="flex min-h-0 flex-1 gap-4 overflow-y-auto p-4">
          <section className="min-w-0 flex-1 space-y-3">
            <h2 className="text-ui-sm text-muted-foreground">Agents on this machine</h2>
            {agentsQuery.isError ? (
              <p role="alert" className="text-ui-sm text-destructive">
                Could not read the agents installed for this workspace.
              </p>
            ) : readyAgents.length === 0 ? (
              <p className="text-ui-sm text-muted-foreground">
                No installed agents are ready. Install and authenticate an agent in Settings →
                Agents first.
              </p>
            ) : (
              <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
                {readyAgents.map((agent) => {
                  const selected = isAgentSelected(agent.kind);
                  return (
                    <label
                      key={agent.kind}
                      className={[
                        "flex cursor-pointer flex-col gap-2 rounded-lg border bg-card p-3 transition-colors",
                        selected ? "border-foreground/20" : "border-border hover:bg-hover",
                      ].join(" ")}
                    >
                      <div className="flex items-center justify-between gap-2">
                        <Checkbox
                          checked={selected}
                          aria-label={`Select ${agent.displayName}`}
                          onCheckedChange={() => toggleAgent(agent.kind)}
                        />
                        <Badge tone="success">Ready</Badge>
                      </div>
                      <span className="text-ui font-medium text-foreground">
                        {agent.displayName}
                      </span>
                      <span className="truncate text-ui-sm text-muted-foreground">
                        {agent.kind}
                      </span>
                    </label>
                  );
                })}
              </div>
            )}
          </section>

          <section className="min-w-0 flex-1 space-y-3">
            <h2 className="text-ui-sm text-muted-foreground">Tasks</h2>
            {selectedCount === 0 ? (
              <p className="text-ui-sm text-muted-foreground">
                Select at least two agents to run them in parallel.
              </p>
            ) : (
              <div className="space-y-3">
                {Array.from(selectedAgentKinds).map((kind) => {
                  const agent = readyAgents.find((candidate) => candidate.kind === kind);
                  if (!agent) {
                    return null;
                  }
                  return (
                    <div key={kind} className="space-y-1">
                      <label className="block text-ui-sm font-medium text-foreground">
                        {agent.displayName}
                        <Textarea
                          className="mt-1"
                          rows={3}
                          placeholder={`What should ${agent.displayName} do?`}
                          value={tasks[kind] ?? ""}
                          onChange={(event) => updateTask(kind, event.currentTarget.value)}
                        />
                      </label>
                    </div>
                  );
                })}
                {selectedCount < 2 ? (
                  <p className="text-ui-sm text-muted-foreground">
                    Select one more agent to launch in parallel.
                  </p>
                ) : !allTasksFilled ? (
                  <p role="alert" className="text-ui-sm text-destructive">
                    Give every selected agent a task before launching.
                  </p>
                ) : null}
              </div>
            )}

            {launchedSessionIds.length > 0 ? (
              <div className="space-y-2 border-t border-border pt-3">
                <h2 className="text-ui-sm text-muted-foreground">Launched</h2>
                <div className="flex flex-wrap gap-2">
                  {launchedSessionIds.map((id) => (
                    <Button
                      key={id}
                      size="sm"
                      variant="secondary"
                      onClick={() => void navigate(`${APP_ROUTES.home}?session=${id}`)}
                    >
                      Open {id.slice(0, 8)}
                    </Button>
                  ))}
                </div>
              </div>
            ) : null}
          </section>
        </div>
      </div>
    </MainSidebarPageShell>
  );
}
