# Client setup

How to add Aseprite MCP to common MCP clients, and how to make each one ask before three tools run:

| Tool | Why it should ask |
| --- | --- |
| `run_lua_script` | Runs any Lua code with Aseprite's permissions, including file access |
| `start_preview_server` | Serves a folder over HTTP on `127.0.0.1` |
| `stop_preview_server` | Stops a preview server |

Every other tool works on the sprites and images you name. Each section below lets those run freely and asks only for these three. Many clients prompt before every MCP tool by default; if yours does and you are happy with that, the approval settings are optional.

Client settings change often. These instructions follow each client's documentation as of December 2026; the links point to the current version.

## Before you start

[Install the server](../README.md#quick-start) and note the full path the installer printed. The examples use:

| System | Path |
| --- | --- |
| Linux | `/home/you/.local/bin/aseprite-mcp-rust` |
| macOS | `/Users/you/.local/bin/aseprite-mcp-rust` |
| Windows | `C:\Users\you\.local\bin\aseprite-mcp-rust.exe`, written `C:\\Users\\you\\.local\\bin\\aseprite-mcp-rust.exe` in JSON |

Use the full path. JSON and TOML files don't expand `~`, and apps started from a desktop launcher often have a shorter `PATH` than your terminal.

**Aseprite path.** If `aseprite-mcp-rust --check` could not find Aseprite, set `ASEPRITE_PATH` for the server:

- JSON files: `"env": { "ASEPRITE_PATH": "/path/to/aseprite" }` inside the server entry
- Codex: `env = { ASEPRITE_PATH = "/path/to/aseprite" }` in `[mcp_servers.aseprite]`
- Claude Code: `--env ASEPRITE_PATH=/path/to/aseprite`

**Timeouts.** Aseprite runs are stopped after `ASEPRITE_TIMEOUT_SECONDS` (60 by default). Where a client has a shorter or equal tool timeout, the examples raise it to 130 seconds, so Aseprite's own limit stops a stuck run first and the error explains why.

**Name.** The examples call the server `aseprite`. Approval rules use that name, for example `mcp__aseprite__run_lua_script`; change both if you pick another.

## Claude Code

```sh
claude mcp add --scope user aseprite -- ~/.local/bin/aseprite-mcp-rust
```

With an Aseprite path, put another option between `--env` and the name: `claude mcp add --env ASEPRITE_PATH=/path/to/aseprite --scope user aseprite -- ~/.local/bin/aseprite-mcp-rust`.

To allow every tool except the three, add this to `~/.claude/settings.json`. Claude Code checks `ask` rules before `allow` rules:

```json
{
  "permissions": {
    "allow": ["mcp__aseprite__*"],
    "ask": [
      "mcp__aseprite__run_lua_script",
      "mcp__aseprite__start_preview_server",
      "mcp__aseprite__stop_preview_server"
    ]
  }
}
```

Claude Code has no tool time limit by default. Docs: [MCP](https://code.claude.com/docs/en/mcp), [permissions](https://code.claude.com/docs/en/permissions).

## Claude Desktop

Open **Settings → Developer → Edit Config**, or edit the file directly:

- macOS: `~/Library/Application Support/Claude/claude_desktop_config.json`
- Windows: `%APPDATA%\Claude\claude_desktop_config.json`
- Linux: `~/.config/Claude/claude_desktop_config.json`

```json
{
  "mcpServers": {
    "aseprite": {
      "command": "/Users/you/.local/bin/aseprite-mcp-rust"
    }
  }
}
```

Quit Claude Desktop completely and start it again. Claude asks before it uses a tool. For `run_lua_script`, `start_preview_server` and `stop_preview_server`, allow one call at a time instead of always allowing them. The server's log is `mcp-server-aseprite.log` in `~/Library/Logs/Claude`, `%APPDATA%\Claude\logs` or `~/.config/Claude/logs`. Docs: [Connect to local MCP servers](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

## Codex

Add to `~/.codex/config.toml`:

```toml
[mcp_servers.aseprite]
command = "/home/you/.local/bin/aseprite-mcp-rust"
tool_timeout_sec = 130

[mcp_servers.aseprite.tools.run_lua_script]
approval_mode = "prompt"

[mcp_servers.aseprite.tools.start_preview_server]
approval_mode = "prompt"

[mcp_servers.aseprite.tools.stop_preview_server]
approval_mode = "prompt"
```

Codex stops tool calls after 60 seconds unless `tool_timeout_sec` is set. To let the other tools run without prompts, add `default_tools_approval_mode = "approve"` to `[mcp_servers.aseprite]`; the per-tool settings still apply. Docs: [MCP](https://developers.openai.com/codex/mcp), [configuration reference](https://developers.openai.com/codex/config-file/config-reference).

## Cursor

Cursor's documentation now calls the product Grok Build. Add the server to `~/.cursor/mcp.json`, or to `.cursor/mcp.json` in one project:

```json
{
  "mcpServers": {
    "aseprite": {
      "type": "stdio",
      "command": "/home/you/.local/bin/aseprite-mcp-rust"
    }
  }
}
```

Cursor asks before MCP tools by default. Approvals depend on the run mode in **Settings → Agents → Approvals & Execution**:

- **Allowlist**: only allowlisted tools run without asking. Allowlist the Aseprite tools you use, but never the three above. This is the only mode that is guaranteed to ask.
- **Auto-review**: a model decides which calls need you. Steer it with `~/.cursor/permissions.json`:

  ```json
  {
    "autoRun": {
      "block_instructions": [
        "Calls to the aseprite MCP tools run_lua_script, start_preview_server and stop_preview_server should go through approval first."
      ]
    }
  }
  ```

- **Run Everything**: nothing asks. Avoid it with this server.

Docs: [MCP](https://cursor.com/docs/context/mcp), [run modes](https://cursor.com/docs/agent/security/run-modes).

## Devin Desktop (formerly Windsurf)

Add the server to `~/.config/devin/mcp_config.json` (`%APPDATA%\devin\mcp_config.json` on Windows), or to `.devin/mcp_config.json` in one project:

```json
{
  "mcpServers": {
    "aseprite": {
      "command": "/home/you/.local/bin/aseprite-mcp-rust"
    }
  }
}
```

Devin asks before every MCP tool by default. To allow all other tools, add rules to `~/.config/devin/config.json` (`%APPDATA%\devin\config.json` on Windows), or in **Devin Local settings** under **Allow** and **Ask**. A rule for one tool takes precedence over a rule for the whole server:

```json
{
  "permissions": {
    "allow": ["mcp__aseprite__*"],
    "ask": [
      "mcp__aseprite__run_lua_script",
      "mcp__aseprite__start_preview_server",
      "mcp__aseprite__stop_preview_server"
    ]
  }
}
```

Docs: [MCP configuration](https://docs.devin.ai/cli/extensibility/mcp/configuration), [permissions](https://docs.devin.ai/cli/reference/permissions).

## Gemini CLI

```sh
gemini mcp add -s user aseprite /home/you/.local/bin/aseprite-mcp-rust
```

Or add it to `~/.gemini/settings.json` yourself:

```json
{
  "mcpServers": {
    "aseprite": {
      "command": "/home/you/.local/bin/aseprite-mcp-rust",
      "trust": false
    }
  }
}
```

Keep `"trust": false`, the default: `true` skips every confirmation for the server. To keep asking for the three tools even after you allow the server for later sessions, add a policy file such as `~/.gemini/policies/aseprite.toml`:

```toml
[[rule]]
mcpName = "aseprite"
toolName = "run_lua_script"
decision = "ask_user"
priority = 900

[[rule]]
mcpName = "aseprite"
toolName = "start_preview_server"
decision = "ask_user"
priority = 900

[[rule]]
mcpName = "aseprite"
toolName = "stop_preview_server"
decision = "ask_user"
priority = 900
```

Gemini CLI turns MCP servers off in folders you have not trusted, so trust the folder you work in when it asks. The default tool timeout is 10 minutes. Docs: [MCP servers](https://geminicli.com/docs/tools/mcp-server/), [policy engine](https://geminicli.com/docs/reference/policy-engine/).

## GitHub Copilot in VS Code and Copilot CLI

VS Code's Copilot agent and Copilot CLI read the same user file, `~/.copilot/mcp-config.json` (`$COPILOT_HOME/mcp-config.json` when set). Run **MCP: Add Server**, choose **Command (stdio)** and **Global → Copilot Global**, or edit the file:

```json
{
  "mcpServers": {
    "aseprite": {
      "type": "stdio",
      "command": "/home/you/.local/bin/aseprite-mcp-rust",
      "tools": ["*"]
    }
  }
}
```

For one workspace, put the same entry in `.mcp.json` at the workspace root. The older `.vscode/mcp.json` format with a `servers` key belongs to VS Code's deprecated Local mode.

With the default **Manual permissions**, Copilot asks before tool calls that you have not approved. For the three tools, choose **Allow Once**, not **In this Session** or **Always Allow**, and don't switch the session to **Allow all**. **Chat: Manage Tool Approval** lists and removes saved approvals. Docs: [MCP configuration](https://code.visualstudio.com/docs/agents/reference/mcp-configuration), [approvals](https://code.visualstudio.com/docs/agents/run/approvals).

## Pi

Pi's built-in MCP support reads `~/.pi/agent/mcp.json`:

```sh
pi mcp add aseprite -- ~/.local/bin/aseprite-mcp-rust
```

Then raise the timeout, which defaults to 60 seconds, in `~/.pi/agent/mcp.json`:

```json
{
  "mcpServers": {
    "aseprite": {
      "command": "~/.local/bin/aseprite-mcp-rust",
      "timeout": 130
    }
  }
}
```

Built-in Pi does not ask before tool calls. Approval needs a permission extension. Without one, you can remove `run_lua_script` from the model with `"toolExposure": { "run_lua_script": "hidden" }`. Run `/reload` after changes. Docs: `docs/mcp.md` in Pi's installation.

With the [pi-mcp-adapter](https://github.com/nicobailon/pi-mcp-adapter) extension, which replaces the built-in support, use `~/.config/mcp/mcp.json` and its built-in approvals:

```json
{
  "mcpServers": {
    "aseprite": {
      "command": "/home/you/.local/bin/aseprite-mcp-rust",
      "requestTimeoutMs": 130000,
      "approveTools": ["run_lua_script", "start_preview_server", "stop_preview_server"]
    }
  }
}
```

## Other clients

Most clients accept the `mcpServers` entry shown for Claude Desktop. Use the full path, a tool timeout above 60 seconds and the client's approval settings for the three tools.

## Check the connection

Ask the agent for something harmless, for example:

> Use the aseprite tools to create a 16×16 sprite at /tmp/mcp-test.aseprite and describe it.

If the server does not start, run the configured command with `--check` in a terminal, then read the client's MCP log. [Troubleshooting](../README.md#troubleshooting) lists common problems.
