<div align="center">

<p>
  <img src="./assets/readme/proliferate-x-icon.png" width="128" alt="Proliferate X app icon" />
</p>

<h1>Proliferate X</h1>

<h3>The open-source AI IDE, built for a local-first macOS workflow</h3>

<p>
  <a href="https://github.com/mshanghai570/proliferate-x/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/mshanghai570/proliferate-x?style=flat&amp;logo=github&amp;label=stars" /></a>
  <a href="https://github.com/proliferate-ai/proliferate"><img alt="Upstream" src="https://img.shields.io/badge/upstream-proliferate--ai%2Fproliferate-0969DA?style=flat" /></a>
  <a href="./LICENSE"><img alt="License" src="https://img.shields.io/badge/license-AGPL--3.0-blue?style=flat" /></a>
  <a href="https://github.com/mshanghai570/proliferate-x/actions/workflows/build-intel-dmg.yml"><img alt="Intel preview build" src="https://img.shields.io/badge/build-Intel%20preview-0969DA?style=flat" /></a>
  <img alt="macOS" src="https://img.shields.io/badge/macOS-15%2B-111318?style=flat&amp;logo=apple&amp;logoColor=white" />
</p>

<br />

Run Claude Code, Codex, OpenCode, Cursor, Grok, and custom ACP agents in parallel, in one workspace.<br />
Each task gets an isolated git worktree for its branch, terminal, conversation, and review state.

<br />

<p>
  <a href="#install-the-intel-preview-dmg"><strong>Install the Intel preview</strong></a>
  &nbsp;&bull;&nbsp;
  <a href="#build-and-run-from-source">Build from source</a>
  &nbsp;&bull;&nbsp;
  <a href="#new-in-proliferate-x">New features</a>
  &nbsp;&bull;&nbsp;
  <a href="#screenshots">Screenshots</a>
  &nbsp;&bull;&nbsp;
  <a href="./specs/README.md">System specs</a>
</p>

<img width="full" alt="Proliferate X workspace" src="./assets/readme/hero.png" />

</div>

## What Proliferate X is

Proliferate X is a fork of [Proliferate](https://github.com/proliferate-ai/proliferate),
the open-source AI IDE, maintained as a personal daily-driver build for Apple
silicon and Intel Macs. It runs each coding agent through its native harness,
gives every task its own git worktree, terminal, conversation, and review state,
and keeps work local unless you choose to sign in to a control plane.

The desktop app identifies itself as **Proliferate X** while keeping the upstream
internal identities — bundle identifier, deep-link schemes, service names, and
storage keys — so existing accounts, auth callbacks, and self-hosted deployments
keep working. Everything below is an addition or a hardening change on top of
upstream, and the feature list is limited to what this build actually ships.

## New in Proliferate X

| Area | What it does |
| --- | --- |
| **Proliferate X identity** | App display name, dock and bundle icons, in-app wordmark, and DMG artwork for this fork's builds |
| **Custom AI providers** | Add OpenAI-compatible endpoints (Chat Completions or Responses) to OpenCode's local provider list, with keys kept in the vault |
| **Custom ACP agents** | Register installed Agent Client Protocol executables with their own command, arguments, and environment |
| **Agent skills** | Import `SKILL.md` packages and resources, then enable them for all repositories or individual ones |
| **Local MCP servers** | HTTP and stdio servers with sealed credentials, a connection test, and per-repository enablement |
| **Extensions marketplace** | Preview Open VSX discovery, package details, installation, inventory, and removal |
| **Appearance** | Import app colors from a strict JSON or VS Code theme subset; set interface and code font families |
| **Preferences file** | Versioned export and import of portable preferences, with secrets and sessions never included |
| **Launch and install reliability** | Start the first chat on the configured agent, open the folder picker natively, keep install manifests after partial failures, and browse repos cloned from a personal account without an organization |
| **Intel preview packaging** | A GitHub Actions workflow that builds, verifies, and uploads a checksummed Intel DMG |

## Screenshots

<p align="center">
  <img src="./assets/readme/screenshots/new-chat.png" width="880" alt="Proliferate X workspace with the sidebar destinations and a new-chat composer" />
</p>

**New chat.** The workspace opens on a single prompt box. Pick a repository,
describe the task — with `@mentions` and `/commands` — and choose the model.
Workspaces, Workflows, Extensions, and Support sit in the sidebar; the start
page offers adding a GitHub repository or configuring default harnesses.

<p align="center">
  <img src="./assets/readme/screenshots/extensions.png" width="880" alt="Extensions destination showing Open VSX discovery results" />
</p>

**Extensions.** Browse Open VSX by name, description, or publisher, filtered by
category and sorted by popularity, then open a package to read its About,
Changelog, Versions, and Capabilities. **Discover** and **Installed** switch the
list.

<p align="center">
  <img src="./assets/readme/screenshots/agent-settings.png" width="880" alt="Agent settings for OpenCode showing runtime status, providers, and models" />
</p>

**Agent settings.** Each harness has one page: runtime readiness on this machine,
its providers, and its model inventory. OpenCode's provider surface adds
OpenAI-compatible endpoints for local sessions, alongside custom agents, skills,
and MCP servers in the same column.

### The macOS surfaces in this build

The Extensions destination is visible by default in the macOS app. It provides
Open VSX discovery, package installation, inventory, and removal. Registry
requests use browser-managed caching without custom headers, which lets the
macOS webview reach the public registry under its CORS policy. Open a package's
details to read its **About**, **Changelog**, **Versions**, and **Capabilities**
tabs; **Discover** and **Installed** switch the list. A package that publishes
themes, icon themes, grammars, snippets, or language declarations installs even
when its manifest also declares a Node/browser entrypoint, code-backed
contributions such as commands and configuration, or extension dependencies and
an extension pack; none of those declarations are loaded or resolved. A package
that declares no supported contribution of its own is refused, and a declared
data file the publisher left out of the archive is tolerated because nothing here
reads those files. Extension themes are not extracted — there are no
**Installed → App color themes** or **Installed → Syntax themes** actions — and
extension code does not activate in the editor. Set
`VITE_EXTENSION_MARKETPLACE=0` when building Desktop to hide the preview.

OpenAI-compatible providers add models to local OpenCode sessions through the
**Providers** section on OpenCode's settings page. They do not create standalone
agents or configure other harnesses. Custom ACP agents are a separate option and
must implement Agent Client Protocol.

## Custom AI providers

OpenCode is the only harness with a custom provider list. Open
**Settings → Agents → OpenCode → Providers**, select the **Local** surface, then
choose **Add OpenAI-compatible provider**.

1. Enter a **Name** for the provider.
2. Enter the **API base URL**, including the API base path, such as `/v1`.
   Proliferate uses the URL as entered.
3. Choose the **API format**, **Chat Completions** or **Responses**, to match the
   provider's API.
4. Enter an **API key** if required. Leave it empty for a keyless server.
5. Enter **Model IDs**, one per line, and choose **Add provider**.

Saved providers appear in the list with an enable switch and **Remove**.
Inventory responses never return keys or full configurations; remove and re-add a
connection to change it. Managed connections are stored in the control-plane
vault, so they need a reachable, signed-in Proliferate account. In a local
runtime, an OpenCode sign-in that already exists on the machine also counts when
OpenCode starts, so the harness does not report itself as unconfigured.

Models appear in the model picker once the runtime refreshes OpenCode's
available models. Saving does not test connectivity or confirm coding tool
support. Changes apply to new agent processes; running sessions keep the
credentials they started with. Other harnesses keep their own authentication and
provider settings.

## Custom ACP agents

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

## Agent skills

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

## Local MCP servers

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

## Appearance

Appearance settings cover built-in color modes and text sizing. The macOS app
can import core app colors from a readable, strict JSON or VS Code color theme
with `type`, `editor.background`, and `editor.foreground`, under **Settings →
Appearance → Imported theme**. Token font styles, semantic-token overrides,
includes, and external token files are unsupported. Theme files must use
six-digit hex color values without comments or trailing commas. In the macOS app,
enter installed font family names for interface and code text under **Settings →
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

## Preferences file

**Settings → General → Preferences file** exports a versioned JSON file of
portable preferences and imports one back. Exports cover appearance and session
defaults. API keys, provider profiles, account sessions, MCP credentials,
repositories, workspaces, and sessions are never written to the file, and
imports reject anything that is not a valid export of a supported version.
After importing, sign in again and re-enter provider keys.

## Reliability fixes in this fork

- A workspace with a configured, ready agent starts its first chat on that agent
  instead of asking for provider setup again.
- The macOS folder picker opens on the main thread, so adding a local folder no
  longer hangs behind the webview.
- A partially failed adapter install keeps the manifest it already recorded, so
  the next launch can repair it instead of reinstalling from scratch.
- A repository cloned from a personal GitHub account can be browsed and added
  without selecting an organization.
- An unreachable private adapter is reported once, instead of repeating the
  install toast on every attempt.

## Not included in this build

This fork does not include the agent-rules or project-context surfaces described
in upstream Proliferate. There is no Settings → Agents → Rules page, no
per-repository Markdown rule override or launch delivery, and no local project
index or composer **Project context** picker. Repository instruction files that
an agent reads by itself still apply.

Extension hosting is the other deliberate gap: packages install and report their
declared contributions, but extension code never activates, package themes are
not extracted into the editor, and OAuth setup and per-agent MCP server selection
are unavailable. Distribution is a preview: builds are ad-hoc signed, not
notarized, and no versioned GitHub Release is published.

## Supported agents

Proliferate X runs each agent through its native harness.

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

## Install the Intel preview DMG

The **Build Intel preview DMG** workflow builds branch `build/intel-dmg` on a
GitHub-hosted Intel Mac. Find the run under **Actions**, then download
`proliferate-x-preview-intel-dmg` from its artifacts. The download contains
`Proliferate-X-Preview-intel.dmg`, `SHA256SUMS`, and build information
identifying the source commit. Verify the checksum before installing:

```bash
shasum -a 256 -c SHA256SUMS
```

The preview requires macOS 15 or newer. It has its own app identifier, is
ad-hoc signed without Apple notarization, and has automatic updates disabled, so
macOS may require manual approval to open it. Ad-hoc signatures can also cause
Keychain permission prompts or require signing in again after a rebuild.

This build ships without the bundled agent seed, so managed Claude and Codex
adapter preparation runs from npm on first use and fails where the private
adapter repositories are unreachable. OpenCode installs directly, and existing
ACP executables can be registered under **Custom agents**.

## Build and run from source

Requirements:

- Rust through `rustup` (the repository pins its toolchain in `rust-toolchain.toml`)
- Node.js 22+
- pnpm
- Python 3.12 and `uv` for the local control plane
- Docker, or existing local Postgres and Redis services
- On macOS, Xcode Command Line Tools for the native desktop build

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
profile with Ctrl-C. Use a different profile name for each worktree. Inspect
profiles and their allocated ports with `make dev-list`.

On first launch, open `http://127.0.0.1:<API-port>/setup`, using the API port
shown for the profile. Read the setup token from the private file named by
`SETUP_TOKEN_FILE` in your local settings, then create your local owner account.
Sign in with that account in the app to use the credential vault. Keep the local
settings file: its encryption key protects saved credentials. See
[local account setup](./guides/local/feature-worktree-auth.md#layer-b--feature-needs-a-real-backend-session-adminorgauthed-apis)
for details.

With npm 11.19.0, managed Claude/Codex adapter preparation can fail with
`EALLOWSCRIPTS` when the user npm configuration contains `allow-scripts`; npm
tracks this in [its Git-dependency preparation issue](https://github.com/npm/cli/issues/9783).
OpenCode installs directly, and existing ACP executables can be registered under
**Custom agents**.

For the desktop and local runtime without a control plane:

```bash
make install
make dev-local
```

This mode uses the agents' own authentication. Managed custom provider settings
require a reachable, signed-in control plane for the encrypted vault. See
[running locally](./guides/local/README.md) for database prerequisites and
[dev profiles](./guides/local/dev-profiles.md) for profile state, ports,
generated Tauri config, and app labels.

## Sign in and the control plane

Local ACP agents do not require a Proliferate account. Open **Settings → Agents**,
choose the agent, then use **Agent sign-in → Authenticate** to open its supported
login flow on this Mac. Complete the provider's login in the terminal or browser;
**Refresh agent sign-in** checks credentials already saved by the provider CLI.
Agents without an in-app login command use their documented CLI login.

Proliferate account sign-in is separate: it needs a reachable, configured control
plane. The preview targets Proliferate's hosted service at
`https://app.proliferate.com/api`. Open **Settings → Account** for the sign-in
methods that service supports. If it is unavailable, retry from the same screen;
local agent login, API providers, skills, and project MCP settings remain
available.

**Account server → Connect to a server** opens server validation and confirmation
before changing the saved endpoint and restarting the app. Existing local or
self-hosted overrides can choose **Use Proliferate hosted service**. Overrides in
`~/.proliferate/config.json` take precedence over the packaged default. The
preview registers `proliferate-local://auth/callback` for browser login, separate
from the production app's `proliferate` scheme, so the service must accept that
callback and be online for hosted sign-in to complete.

## Self-hosting

The full control plane is self-hostable. Start with the upstream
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

## Repository layout

| Path | What lives there |
| --- | --- |
| `apps/desktop` | The macOS app: Tauri host, native commands, packaging |
| `apps/web`, `apps/mobile` | Web and mobile clients |
| `apps/packages/product-client` | Shared product UI, hooks, and copy used by every client |
| `anyharness` | The runtime that executes agent sessions, plus its SDKs |
| `server` | The control plane: API, auth, organizations, gateway |
| `cloud` | Cloud client SDKs |
| `specs`, `guides`, `adrs` | System specs, how-to guides, and decision records |

## Documentation

- [System specs](./specs/README.md) — one spec per system, with the code map
- [Guides](./guides/README.md) — releases, debugging, and local setup
- [Contributing](./CONTRIBUTING.md) — workflow and standards
- [Security](./SECURITY.md) — how to report vulnerabilities
- [Third-party notices](./THIRD_PARTY_NOTICES.md)

## License

[AGPL-3.0](./LICENSE). Proliferate X is a fork of
[Proliferate](https://github.com/proliferate-ai/proliferate); upstream
copyright and license terms are unchanged, and the modifications in this
repository are released under the same license.