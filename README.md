<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./docs/lowfat_logo_dark.svg">
    <img src="./docs/lowfat_logo_light.svg" alt="lowfat-extended logo" width="700">
  </picture>
</p>

> **lowfat-extended** — a fork that massively extends [lowfat](https://github.com/zdk/lowfat) with more embedded plugins, built-in processors, and real-world coverage. lowfat set the foundations — this is our turn to extend it for production use.

lowfat is a lightweight CLI tool that reduces AI token costs by filtering unnecessary CLI output before it reaches your agent.

<p align="center">
  <img src="docs/demo.gif" alt="lowfat demo: condensing verbose CLI output before it reaches the agent" width="700">
</p>

### Core philosophy

- **Lightweight** — Small single binary, small core; but extensible.
- **Local-first** — No telemetry; you own your data.
- **Composable** — UNIX-style pipes, mix built-ins and your own filters; not magic.
- **User-owned** — `lowfat history` shows what you run most; allow you to customize for your usecase.

## What lowfat-extended adds

Compared to upstream lowfat (6 curated built-in filters), lowfat-extended ships **33 embedded plugins** covering the developer ecosystem:

| Command | Plugin | Subcommands covered |
|---------|--------|-------------------|
| `git` | git-compact | status, diff, log, show |
| `docker` | docker-compact | ps, images, logs, build, pull, compose |
| `cargo` | cargo-compact | build, check, test, clippy |
| `npm` | npm-compact | install, ci, test, audit, run |
| `go` | go-compact | build, install, test, vet, run, mod |
| `kubectl` | kubectl-compact | get, logs, events, describe, apply |
| `terraform` / `tofu` | terraform-compact | plan, apply, destroy, output |
| `systemctl` | systemctl-compact | status, is-active, list-units |
| `journalctl` | journalctl-compact | all (level-filtered) |
| `ls` | ls-compact | all |
| `find` | find-compact | all |
| `grep` | grep-compact | all |
| `tree` | tree-compact | all |
| `aws` | aws-compact | s3, ec2, iam, lambda, sts, logs, cloudformation, ssm, eks, rds |
| `pip` / `pip3` | pip-compact | install, list, show, audit, freeze, uninstall, download, check, compile |
| `yarn` | yarn-compact | add, install, build, test, audit, upgrade, remove, lint, format |
| `pnpm` | pnpm-compact | add, install, build, test, audit, update, remove, run, lint |
| `brew` | brew-compact | install, update, upgrade, list, info, doctor, outdated, search, uninstall, pin |
| `helm` | helm-compact | install, upgrade, list, status, history, template, lint, get, uninstall, rollback, repo |
| `gh` | gh-compact | pr, issue, repo, run, release, code, auth, search, gist, label |
| `make` / `gmake` | make-compact | all (error-focused) |
| `curl` | curl-compact | verbose curl -v output |
| `podman` | podman-compact | ps, images, logs, build, pull, push, run, stop, rm, rmi, exec, compose, system |
| `ansible` / `ansible-playbook` | ansible-compact | playbook, galaxy, inventory, config |
| `dotnet` | dotnet-compact | build, test, publish, restore, run, pack, list, watch, format, tool |
| `rustup` | rustup-compact | show, install, update, default, toolchain, component, target, override, run |
| `bun` | bun-compact | install, add, remove, build, test, run, pm, update, upgrade, init, create, x |
| `mvn` / `mvnw` | mvn-compact | compile, test, package, install, deploy, clean, verify, site, dependency |
| `flutter` | flutter-compact | doctor, build, test, run, analyze, pub, format, clean, upgrade, devices |
| `just` | just-compact | --list, --summary, --dump, --choose, --init, --show, recipe execution |
| `sops` | sops-compact | encrypt, decrypt, edit, set, unset, rotate, filestatus, keys, publish, updatekeys |
| `act` | act-compact | list, lint, run, check, pull_request, push, workflow_dispatch, schedule |
| `deno` | deno-compact | run, test, compile, bundle, lint, fmt, check, info, cache, task, upgrade, vendor |

### New built-in pipeline processors

All 33 embedded plugins ship with realistic sample output files (`.txt`) and `bench.sh` scripts in their plugin directories. Run `lowfat plugin bench` or `sh bench.sh` inside any plugin directory to see token-savings benchmarks across `lite` / `full` / `ultra` levels.

Beyond the original `strip-ansi`, `truncate`, `token-budget`, `grep`, `cut`, `head`, etc:

| Processor | Syntax | Description |
|-----------|--------|-------------|
| `sort` | `sort` | Sort lines alphabetically |
| `uniq` | `uniq` | Deduplicate consecutive identical lines |
| `collapse` | `collapse` | Collapse repeated lines with count (`line x5`) |
| `sample` | `sample:N` | Take every Nth line |
| `shorten` | `shorten` | Shorten paths to basename only |
| `line-number` | `line-number` | Prefix each line with its line number |
| `reverse` | `reverse` | Reverse line order |
| `json-grep` | `json-grep:.field=regex` | Filter JSON lines by field value |
| `tail` | `tail:N` | Last N lines (mirrors `head`) |
| `trim` | `trim` | Trim leading/trailing whitespace per line |
| `first-word` | `first-word` | Keep only first word of each line |
| `join-lines` | `join-lines` | Join all lines into one (space-separated) |
| `count` | `count` | Prefix each line with line number / total |

### Before / after

`git status` at the `full` level — same signal, less noise.

**Before** — raw `git status`:

```
On branch main
Your branch is up to date with 'origin/main'.

Changes not staged for commit:
  (use "git add <file>..." to update what will be committed)
  (use "git restore <file>..." to discard changes in working directory)
	modified:   crates/lowfat-cli/src/commands/plugin.rs
	modified:   crates/lowfat-cli/src/main.rs

Untracked files:
  (use "git add <file>..." to include in what will be committed)
	plugins/git/git-compact/samples/

no changes added to commit (use "git add" and/or "git commit -a")
```

**After** — `lowfat git status`:

```
On branch main
Changes not staged for commit:
	modified:   crates/lowfat-cli/src/commands/plugin.rs
	modified:   crates/lowfat-cli/src/main.rs
Untracked files:
	plugins/git/git-compact/samples/
```

### Install

```sh
cargo install lowfat
# or
brew install zdk/tools/lowfat
```

Pre-built binaries on [GitHub Releases](https://github.com/zdk/lowfat/releases).

### Setup

Pick one of:

**Claude Code hook** — add to `.claude/settings.json`:

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [{ "type": "command", "command": "lowfat hook" }]
      }
    ]
  }
}
```

**Shell integration** — auto-activates inside agent environments (`CLAUDECODE=1`, `CODEX_ENV`), or set `LOWFAT_ENABLE=1` to force it on any shell:

```sh
echo 'eval "$(lowfat shell-init zsh)"' >> ~/.zshrc   # or ~/.bashrc
```

**OpenCode plugin** — one command, no config editing:

```sh
lowfat opencode install   # writes ~/.config/opencode/plugins/lowfat.ts
```

Restart OpenCode; commands are rewritten transparently before they run.
Uninstall with `lowfat opencode uninstall`.

**Direct usage** — prefix any command:

```sh
lowfat git status
lowfat cargo build
lowfat kubectl get pods
```

### Usage highlights

```sh
# See what's configured and how loud each filter is being
lowfat info                       # status badge + active filters
lowfat info git                   # pipeline for `git`
lowfat info --config              # full resolved config

# See what lowfat has saved you
lowfat stats                      # lifetime token savings
lowfat stats --audit              # recent plugin executions
lowfat history                    # rank commands by potential savings

# Dial the aggressiveness
lowfat level ultra                # max compression
LOWFAT_LEVEL=lite lowfat git log  # one-off override

# Write a plugin
lowfat plugin new terraform       # scaffold ~/.lowfat/plugins/terraform/
lowfat plugin doctor              # check plugins

# Test a plugin against a sample without installing it
cat samples/cargo-build.txt | lowfat filter --explain ./filter.lf --sub=build --level=ultra
```

### Learn more

- **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)** — high-level diagram: CLI, Runner, Plugins, Builtins
- **[docs/CONFIG.md](docs/CONFIG.md)** — `.lowfat` file, env vars, pipeline DSL, built-in processors, the `history` ranking
- **[docs/PLUGINS.md](docs/PLUGINS.md)** — lf-filter (the `.lf` plugin DSL), shell escape hatches, PEP 723 + uv, AI agent prompt

## lowfat-extended vs rtk

[rtk](https://github.com/rtk-ai/rtk) is batteries-included with 100+ command profiles. lowfat-extended takes a different approach: ship the most impactful 13 plugins as curated, high-quality embedded filters, plus a powerful pipeline DSL and 13 additional built-in processors so you can compose your own.

| | lowfat-extended | rtk |
| --- | --- | --- |
| Embedded plugins | 33 curated commands (23 with sample files + bench.sh for `lowfat plugin bench`) | 100+ across many ecosystems |
| Custom filters | `.lf` DSL + shell + Python (PEP 723/uv) | TOML DSL |
| Built-in processors | 24 (incl. sort, collapse, shorten, json-grep, line-number, tail, trim, first-word, join-lines, count) | 10+ |
| Levels | `lite` / `full` / `ultra` with cascading guards | `-l aggressive`, `--ultra-compact` |
| Agent integrations | Claude Code, OpenCode, shell, Pi | 14 tools |
| Telemetry | None — local-only | Opt-in, off by default |
| Savings analytics | `lowfat stats` / `history` (local) | `rtk gain` / `discover` (local) |

## License

Apache-2.0

## Acknowledgements

This project is a fork of [zdk/lowfat](https://github.com/zdk/lowfat) — thanks to the original author for building the foundations.
