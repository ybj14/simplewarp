# Pin the built-in agent to Zhipu Coding Plan

This fork can read the existing OpenCode API credential for `zhipuai-coding-plan`.
It does not need a second copy of the key. Opt in by placing
[providers.example.toml](providers.example.toml) at `~/.simplewarp/providers.toml`
and creating an empty `~/.simplewarp/require-file-provider` beside it. Restart
SimpleWarp after switching modes. Keep both files outside your repositories.

The marker keeps the lock active if the TOML file disappears. In this mode
the built-in agent has one model, `glm-5.4`. Even a stale conversation cannot
change the request target. The inference client reads the TOML file and
`~/.local/share/opencode/auth.json` for each new request. The endpoint and
model must match the example. HTTP redirects are disabled. Missing or invalid
configuration stops the request. Retries use the same provider. A rotated key
takes effect on the next request.

The original AI Keychain entry remains untouched. To deliberately return to
the upstream behavior, move **both** files out of the directory and restart.
External CLI agents and MCP credentials are separate from this setting.
