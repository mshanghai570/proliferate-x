<div align="center">

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/proliferate-wordmark-dark.svg" />
    <img src="./assets/readme/proliferate-wordmark-light.svg" width="320" alt="Proliferate" />
  </picture>
</p>

<h3>The open-source AI IDE</h3>

<p>
  <a href="https://github.com/proliferate-ai/proliferate/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/proliferate-ai/proliferate?style=flat&amp;logo=github&amp;label=stars" /></a>
  <a href="https://proliferate.com/changelog"><img alt="Latest release" src="https://img.shields.io/badge/release-changelog-0969DA?style=flat" /></a>
  <a href="./LICENSE"><img alt="License" src="https://img.shields.io/badge/license-AGPL--3.0-blue?style=flat" /></a>
  <a href="https://proliferate.com/docs"><img alt="Docs" src="https://img.shields.io/badge/docs-view-0969DA?style=flat" /></a>
  <a href="https://proliferate.com"><img alt="Website" src="https://img.shields.io/badge/website-visit-0969DA?style=flat" /></a>
  <a href="https://discord.gg/2RVNNzEZnj"><img alt="Discord" src="https://img.shields.io/badge/discord-join-5865F2?style=flat&amp;logo=discord&amp;logoColor=white" /></a>
</p>

<br />

Run Claude Code, Codex, OpenCode, Cursor, Grok, and custom ACP agents in parallel, in one workspace.<br />
Each task gets an isolated git worktree for its branch, terminal, conversation, and review state.

<br />

<p>
  <a href="https://proliferate.com"><strong>Download for macOS</strong></a>
  &nbsp;&bull;&nbsp;
  <a href="https://proliferate.com/docs">Documentation</a>
  &nbsp;&bull;&nbsp;
  <a href="https://proliferate.com/changelog">Changelog</a>
  &nbsp;&bull;&nbsp;
  <a href="https://discord.gg/2RVNNzEZnj">Discord</a>
</p>

<img width="full" alt="Proliferate" src="./assets/readme/hero.png" />

</div>

## Features

- **[Native harnesses](https://proliferate.com/docs/product/agents)** - Claude Code, Codex, OpenCode, Cursor, Grok, and more
- **Custom AI providers** - add OpenAI-compatible endpoints (Chat Completions or Responses) to OpenCode's provider list; credentials live in the control-plane vault and are delivered to the harness at launch
- **Custom ACP agents** - connect installed agents with their own command, arguments, and environment
- **Agent skills** - import `SKILL.md` packages and resources, then enable them for all repositories or individual repositories
- **[Worktree workspaces](https://proliferate.com/docs/product/workspaces)** - an isolated branch and working directory for every task
- **[Parallel agents](https://proliferate.com/docs/concepts/parallel-agents)** - run agents side by side in the same workspace, each on its own task
- **[Subagents](https://proliferate.com/docs/features/subagents)** - agents delegate scoped work to child agents and pick the results back up when they finish
- **[Integrations](https://proliferate.com/docs/product/integrations)** - MCPs, skills, Computer Use, Browser Use, and custom tools, configured once and shared by every agent
- **Local MCP servers** - configure HTTP and stdio servers for local agent sessions, with sealed credentials, a connection test, and per-repository enablement
- **Extensions marketplace (preview)** - browse Open VSX extensions, install supported declarative packages, inspect versions, and remove them in the macOS app; extension code remains inactive
- **[Workflows](https://proliferate.com/docs/product/workflows)** - recurring and event-driven agent runs: nightly review passes, triage on alerts, dependency bumps

Personal Intel preview builds run in GitHub Actions through
**Build Intel preview DMG**. Feature branches can be built by manually starting
that workflow with the desired branch. Download the DMG from that run's artifacts. The separate Preview app requires
macOS 15+, is ad-hoc signed without notarization. Account features connect to
`https://app.proliferate.com/api` by default. Account sign-in is optional; local
agents, API providers, and project MCP settings use the bundled runtime.

### Daily-driver release audit

The release target is a versioned, ad-hoc-signed DMG published on GitHub, with
checksums and release notes. Apple notarization is unavailable for this build.
Current qualification status:

| Area | Current state |
| --- | --- |
| Local agent login | In-app provider login and refresh available without a product account; client workflow checks pass. Live provider login still needs hands-on qualification. |
| Proliferate account | Client connection and callback checks pass; hosted service returned `503 DEPLOYMENT_PAUSED` during the audit. |
| Project RAG | Not included in this fork build: no local index, cited search, or composer project-context picker. |
| Per-agent rules | Not included in this fork build: no rules storage, repository override, or Settings → Agents → Rules page. |
| Marketplace, MCP, skills | Implemented scopes are described below; executable extension hosting is unavailable. |
| Distribution | GitHub builds produce verified DMG artifacts; no versioned daily-driver release has been published. |

### Agent rules and project context

This fork does not include the agent-rules or project-context surfaces described
in upstream Proliferate. There is no Settings → Agents → Rules page, no
per-repository Markdown rule override or launch delivery, and no local project
index or composer **Project context** picker. Repository instruction files that
an agent reads by itself still apply.

The
[macOS fork release procedure](guides/deploying/releases.md#fork-intel-preview)
describes native DMG builds and versioned GitHub publication without Apple
credentials.

### Current macOS customization scope

The Extensions destination is visible by default in the macOS app. It provides
Open VSX discovery, package installation, inventory, and removal. Registry
requests use browser-managed caching without custom headers, allowing the
macOS webview to access the public registry under its CORS policy. Open a
package's details to read its **About**, **Changelog**, **Versions**, and
**Capabilities** tabs; **Discover** and **Installed** switch the list. A package
that publishes themes, icon themes, grammars, snippets, or language
declarations installs even when its manifest also declares a Node/browser
entrypoint, code-backed contributions such as commands and configuration, or
extension dependencies and an extension pack; none of those declarations are
loaded or resolved. A package that declares no supported contribution of its
own is refused. A declared data file the publisher left out of its archive is
tolerated because nothing here reads those files; a declared path occupied by
a directory or symlink is still refused. Extension themes are not extracted: there are no **Installed → App color themes** or **Installed → Syntax themes**
actions, and syntax colors are not imported from packages. Theme includes are
unsupported, and extension code does not activate in the editor. Set
`VITE_EXTENSION_MARKETPLACE=0` when building Desktop to hide the preview.

OpenAI-compatible providers add models to local OpenCode sessions through the
**Providers** section on OpenCode's settings page, using the control-plane
vault. They do not create standalone agents or configure other harnesses.
Custom ACP agents are a separate option and must implement Agent Client
Protocol. MCP tools are available through supported integrations and local
project server settings described below. Appearance
settings cover built-in color modes and text sizing. The macOS app can import
core app colors from a readable, strict JSON or VS Code color theme with `type`,
`editor.background`, and `editor.foreground`, under **Settings → Appearance →
Imported theme**. Token font styles, semantic-token overrides, includes, and
external token files are unsupported. Theme files must use six-digit hex color
values without comments or trailing commas. In the macOS app, enter
installed font family names for interface and code text under **Settings →
Appearance**. The Mac font list offers suggestions; an unavailable manually
entered family falls back to the built-in font.

A minimal file for **Settings → Appearance → Imported app colors**:

```json
{
  "name": "Midnight",
  "type": "dark",
  "colors": {
    "editor.background": "#101820",
    "editor.foreground": "#FFFFFF"
  }
}
```

### macOS product direction

The following goals describe work to make the macOS app a complete coding
workspace. They are not claims about current availability.

- **Extension marketplace:** discover, install, update, enable, disable, and
  remove editor extensions. Activate supported themes, language features,
  snippets, and other contributions in the running editor, with visible
  compatibility and permissions.
- **Built-in multi-agent orchestration:** run dual-agent setups and larger
  agent swarms on one project. Choose the harness, provider, model, and
  instructions for each agent, then coordinate and review their work in the
  app. One setup should be able to pair an OpenCode model with Codex without
  requiring an agent skill to orchestrate them.
- **Provider choice per agent:** configure compatible model providers as a
  first-class capability alongside native harnesses and ACP agents.
- **Project RAG:** index project content, retrieve relevant context for agent
  tasks, and show what information is indexed and sent to a model.
- **MCP management:** extend local project server management with connection
  checks, tool inspection, OAuth setup, and access controls for individual agents.
- **Editor personalization:** extend syntax themes to font styles, semantic
  tokens, and theme includes; add font previews to the installed-family choices.

These goals can ship in stages. The feature list above should grow only when
the corresponding capability works in the macOS app.

## Supported agents

Proliferate runs each agent through its native harness.

<table>
  <tr>
    <td align="center" width="120">
      <img src="./apps/desktop/public/provider-icons/claude.svg" width="40" height="40" alt="Claude" /><br />
      <strong>Claude</strong>
    </td>
    <td align="center" width="120">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="./apps/desktop/public/provider-icons/openai-dark.svg" />
        <img src="./apps/desktop/public/provider-icons/openai.svg" width="40" height="40" alt="Codex" />
      </picture><br />
      <strong>Codex</strong>
    </td>
    <td align="center" width="120">
      <img src="./apps/desktop/public/provider-icons/opencode.png" width="40" height="40" alt="OpenCode" /><br />
      <strong>OpenCode</strong>
    </td>
    <td align="center" width="120">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/cursor-dark.svg" />
        <img src="./apps/desktop/public/provider-icons/cursor.svg" width="40" height="40" alt="Cursor" />
      </picture><br />
      <strong>Cursor</strong>
    </td>
    <td align="center" width="120">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="./assets/readme/grok-dark.svg" />
        <img src="./assets/readme/grok.svg" width="40" height="40" alt="Grok" />
      </picture><br />
      <strong>Grok</strong>
    </td>
  </tr>
</table>

## Connect a custom AI provider

OpenCode is the only harness with a custom provider list. Open
**Settings → Agents → OpenCode → Providers**, select the **Local** surface, then
choose **Add OpenAI-compatible provider**. These connections are stored in the
control-plane vault, so they need a reachable, signed-in Proliferate account.
Custom ACP agents have a separate settings page.

1. Enter a **Name** for the provider.
2. Enter the **API base URL**, including the API base path, such as `/v1`.
   Proliferate uses the URL as entered.
3. Choose the **API format**, **Chat Completions** or **Responses**, to match the
   provider's API.
4. Enter an **API key** if required. Leave it empty for a keyless server.
5. Enter **Model IDs**, one per line, and choose **Add provider**.

Saved providers appear in the list with an enable switch and **Remove**.
Inventory responses never return keys or full configurations; remove and re-add a
connection to change it.

Models appear in the model picker once the runtime refreshes OpenCode's
available models. Saving does not test connectivity or confirm coding tool
support. Changes apply to new agent processes; running sessions keep the
credentials they started with. Other harnesses keep their own authentication and
provider settings.

## Connect a local project MCP server

In the macOS app, open **Settings → Agents → MCP servers**, select the **Local**
surface, then choose **Add server**.

1. Enter a **Server name** and an optional **Description**.
2. Choose the **Transport**: **HTTP endpoint** for a URL and headers, or
   **Command (stdio)** for a command, arguments (one per line), and environment
   variables. A command can be an absolute executable path or a command on the
   app's shell `PATH`; arguments are passed separately, without shell expansion.
3. Choose **Add credential** for each header or environment value that is a
   secret, then choose **Add server**.

**Test connection** runs against a saved server and reports how many tools it
exposed. A server's **Enablement scope** is either **User default across
repositories** or a repository whose choice overrides the default, including in
that repository's worktrees. **Remove server** deletes it from every scope. Each
runtime holds up to 32 servers.

Configurations and credentials are sealed in the local runtime database with the
runtime data key; a runtime without that key reports that MCP management is
unavailable. Secret values cannot be read back from the settings screen. To
change a server, remove it and add it again.

Enabled servers are passed to supported agent harnesses when a session process
starts, including sessions in that repository's worktrees. Delete or disable a
server to exclude it from future launches. Running sessions keep their current
tools until their process stops. Start a new session to use saved changes
immediately. Harness support determines which transports and tools are usable;
OAuth setup and per-agent server selection are not available. MCP settings
remain local and are not exported with workspace archives.

## Connect an ACP agent

For local sessions, open **Settings → Agents → Custom agents → Connect agent**.
Enter a name, the installed executable's absolute path or command on `PATH`,
arguments as a JSON array (for example, `["--acp"]`), and optional environment
values as a JSON object. The executable must speak Agent Client Protocol over
standard input and output; an ordinary chat API endpoint is configured as a
provider instead.

Proliferate discovers the agent's models and controls through ACP and presents
them in the existing agent picker. Use **Refresh models** to request discovery
again. Custom agents are installed and updated by you. Their registrations and
environment values stay on the local runtime, with environment values hidden
after saving.

An agent must advertise model choices through ACP to appear in the model picker.

Removing a registration leaves running sessions alone, but sessions using it
cannot launch again without that registration.

## Sign in to local agents

Local ACP agents do not require a Proliferate account. Open **Settings → Agents**,
choose the agent, then use **Agent sign-in → Authenticate** to open its supported
login flow on this Mac. Complete the provider's login in the terminal/browser;
**Refresh agent sign-in** checks credentials already saved by the provider CLI.
Agents without an in-app login command use their documented CLI login. For
custom endpoint connections, use **Settings → Agents → OpenCode → Providers**.

Proliferate account sign-in is separate: it needs a reachable, configured control
plane. The personal preview targets Proliferate's hosted service at
`https://app.proliferate.com/api`. Open **Settings → Account** for the sign-in
methods supported by that service. If the service is unavailable, retry the
account connection from the same screen; local agent login, API providers,
skills, and project MCP settings remain available.

**Account server → Connect to a server** opens server validation and confirmation
before changing the saved endpoint and restarting the app. Existing local or
self-hosted overrides can choose **Use Proliferate hosted service**. Overrides in
`~/.proliferate/config.json` take precedence over the packaged default. The
preview registers `proliferate-local://auth/callback` for browser login, separate
from the production app's `proliferate` scheme. The service must accept this
callback and be online for hosted sign-in to complete.

## Use agent skills

Open **Settings → Agents → Skills** and choose **Import skill folder** for a
directory with a root `SKILL.md` and any relative resources referenced by the
instructions. A package holds up to 128 files and 1 MiB. Imports start disabled.
Choose **Enablement scope** to enable a package as the **User default across
repositories**, or pick a repository whose choice overrides the default,
including in that repository's worktrees.

Enabled instructions are delivered when an agent session launches. Resource
files are copied into a private `.proliferate-skills` directory in the workspace
so the agent can read them. These copies remain available for session resumption
and can appear as untracked files unless ignored by the repository. Skills add
instructions and resources; they do not grant tools or permissions or execute
scripts automatically. Changes to enablement apply to subsequent launches.

## Self-hosting

The full Proliferate control plane is self-hostable. Start with the
[deployment docs](https://proliferate.com/docs/deployment), which cover Docker,
AWS, GCP, Azure, Kubernetes, and air-gapped operation.

- **Docker Compose:** [self-hosted-deploy.md](./guides/deploying/self-hosted-deploy.md)
  runs Caddy, Postgres, and the API, with bootstrap and update scripts
- **AWS (one-click):** [self-hosted-aws.md](./guides/deploying/self-hosted-aws.md)
  is a CloudFormation wrapper that provisions the stack on EC2
- **Configuration:** [`server/deploy/.env.production.example`](./server/deploy/.env.production.example)
  documents every required and optional setting

Point the desktop app at your control plane by following
[configure desktop](https://proliferate.com/docs/deployment/configure-desktop).
[Open an issue](https://github.com/proliferate-ai/proliferate/issues/new/choose) or ask in
[Discord](https://discord.gg/2RVNNzEZnj) if you hit problems, and see
[SECURITY.md](./SECURITY.md) for reporting vulnerabilities.

## Try the app from source

Requirements:

- Rust through `rustup` (the repository pins its toolchain in `rust-toolchain.toml`)
- Node.js 22+
- pnpm
- Python 3.12 and `uv` for the local control plane
- Docker, or existing local Postgres and Redis services
- On macOS, Xcode Command Line Tools for the native desktop build

For the full app, including the credential vault used by custom providers:

On a fresh checkout, create private local server settings once. This command
refuses to overwrite existing settings:

```bash
python3 - <<'PY'
import os, secrets
from pathlib import Path

settings = (
    f"JWT_SECRET={secrets.token_urlsafe(48)}\n"
    f"CLOUD_SECRET_KEY={secrets.token_urlsafe(48)}\n"
    "SINGLE_ORG_MODE=true\n"
    f"SETUP_TOKEN_FILE={Path.home()}/.proliferate-local/setup-token\n"
)
fd = os.open("server/.env.local", os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
with os.fdopen(fd, "w") as file:
    file.write(settings)
PY
```

Then install and launch:

```bash
make install
make server-install
SINGLE_ORG_MODE=true make dev PROFILE=tryout
```

`make dev` prepares an isolated profile, builds changed components, applies
database migrations, and starts the desktop app, API, runtime, and web client.
The first build can take several minutes. Keep that terminal running; stop the
profile with Ctrl-C. Use a different profile name for each worktree.

Inspect profiles and their allocated ports with:

```bash
make dev-list
```

On first launch, open `http://127.0.0.1:<API-port>/setup`, using the API port
shown for the profile. Read the setup token from the private file named by
`SETUP_TOKEN_FILE` in your local settings, then create your local owner account.
Sign in with that account in the app to use the credential vault. Keep the
local settings file: its encryption key protects saved credentials. See
[local account setup](./guides/local/feature-worktree-auth.md#layer-b--feature-needs-a-real-backend-session-adminorgauthed-apis)
for details.

Check install results in **Settings → Agents**. With npm 11.19.0,
managed Claude/Codex adapter preparation can fail with `EALLOWSCRIPTS` when
the user npm configuration contains `allow-scripts`; npm tracks this in
[its Git-dependency preparation issue](https://github.com/npm/cli/issues/9783).
OpenCode installs directly, and existing ACP executables can be registered
under **Custom agents**.

For the desktop and local runtime without a control plane:

```bash
make install
make dev-local
```

This mode uses the agents' own authentication. Custom provider settings require
a reachable, signed-in control plane for the encrypted vault.

See [running locally](./guides/local/README.md) for database prerequisites and
[dev profiles](./guides/local/dev-profiles.md) for profile state, ports, generated
Tauri config, and app labels. A downloaded release does not contain uncommitted
changes from this checkout; build from source to try these changes.

## Intel preview DMG from GitHub

The fork's **Build Intel preview DMG** workflow builds branch `build/intel-dmg`
on a GitHub-hosted Intel Mac. Find the run under **Actions**, then download
`proliferate-x-preview-intel-dmg` from its artifacts. The download contains
`Proliferate-X-Preview-intel.dmg`, `SHA256SUMS`, and build information identifying
the source commit. Verify the checksum before installing:

```bash
shasum -a 256 -c SHA256SUMS
```

This build ships without the bundled agent seed, so managed Claude and Codex
adapter preparation runs from npm on first use and fails where the private
adapter repositories are unreachable; OpenCode installs directly, and existing
ACP executables can be registered under **Custom agents**.

The preview requires macOS 15 or newer. It has its own app identifier, is
ad-hoc signed without Apple notarization, and has automatic updates disabled.
macOS may require manual approval to open it. Ad-hoc signatures can also cause
Keychain permission prompts or require signing in again after a rebuild.

The preview targets Proliferate's hosted service at
`https://app.proliferate.com/api`, and an override in `~/.proliferate/config.json`
takes precedence. Sign in to a reachable control plane to use the
custom-provider vault. The DMG bundles the runtime, not PostgreSQL, Redis, or the
API server. This workflow only uploads a test artifact; it does not publish a
GitHub Release or an updater.

## Community

Join our community on [Discord](https://discord.gg/2RVNNzEZnj)!

## Contributing

Contributing? See the [Contribution Guide](./CONTRIBUTING.md).

## License

[AGPL-3.0](./LICENSE)
