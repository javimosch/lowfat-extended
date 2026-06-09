//! Plugins bundled into the binary at compile time.
//!
//! These are the canonical replacements for the deleted native Rust filters
//! (git/docker/ls). They ship as **data** — DSL configuration, not Rust code —
//! so the lowfat binary itself only contains coreutils-equivalent logic + the
//! plugin protocol. A user can shadow any bundled plugin by dropping a file
//! at `~/.lowfat/plugins/<category>/<name>/filter.lf` — disk wins over bundled
//! in `discover_plugins`.
//!
//! Only the load-bearing files (`lowfat.toml` + `filter.lf`) are embedded.
//! Samples, BENCHMARK.md, bench.sh, and the legacy filter.sh are deliberately
//! left out of the binary — they're documentation, not runtime. The package
//! `exclude` in Cargo.toml also keeps them out of the published crate tarball.
//!
//! The bundled plugins live in this crate's `embedded/` dir (not the
//! workspace-root `plugins/`, which holds community plugins). They must stay
//! inside the crate: `include_str!` paths can't reach files outside the package
//! root, or `cargo publish` won't ship them.

pub struct EmbeddedPlugin {
    pub category: &'static str,
    pub name: &'static str,
    pub manifest: &'static str,
    pub filter_lf: &'static str,
}

pub const EMBEDDED: &[EmbeddedPlugin] = &[
    EmbeddedPlugin {
        category: "git",
        name: "git-compact",
        manifest: include_str!("../embedded/git/git-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/git/git-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "docker",
        name: "docker-compact",
        manifest: include_str!("../embedded/docker/docker-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/docker/docker-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "ls",
        name: "ls-compact",
        manifest: include_str!("../embedded/ls/ls-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/ls/ls-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "find",
        name: "find-compact",
        manifest: include_str!("../embedded/find/find-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/find/find-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "grep",
        name: "grep-compact",
        manifest: include_str!("../embedded/grep/grep-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/grep/grep-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "tree",
        name: "tree-compact",
        manifest: include_str!("../embedded/tree/tree-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/tree/tree-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "cargo",
        name: "cargo-compact",
        manifest: include_str!("../embedded/cargo/cargo-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/cargo/cargo-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "npm",
        name: "npm-compact",
        manifest: include_str!("../embedded/npm/npm-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/npm/npm-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "go",
        name: "go-compact",
        manifest: include_str!("../embedded/go/go-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/go/go-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "kubectl",
        name: "kubectl-compact",
        manifest: include_str!("../embedded/kubectl/kubectl-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/kubectl/kubectl-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "systemctl",
        name: "systemctl-compact",
        manifest: include_str!("../embedded/systemctl/systemctl-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/systemctl/systemctl-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "journalctl",
        name: "journalctl-compact",
        manifest: include_str!("../embedded/journalctl/journalctl-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/journalctl/journalctl-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "terraform",
        name: "terraform-compact",
        manifest: include_str!("../embedded/terraform/terraform-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/terraform/terraform-compact/filter.lf"),
    },
    // ── Lowfat-extended plugin expansion v2 ──────────────────────
    EmbeddedPlugin {
        category: "aws",
        name: "aws-compact",
        manifest: include_str!("../embedded/aws/aws-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/aws/aws-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "pip",
        name: "pip-compact",
        manifest: include_str!("../embedded/pip/pip-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/pip/pip-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "yarn",
        name: "yarn-compact",
        manifest: include_str!("../embedded/yarn/yarn-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/yarn/yarn-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "pnpm",
        name: "pnpm-compact",
        manifest: include_str!("../embedded/pnpm/pnpm-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/pnpm/pnpm-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "brew",
        name: "brew-compact",
        manifest: include_str!("../embedded/brew/brew-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/brew/brew-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "helm",
        name: "helm-compact",
        manifest: include_str!("../embedded/helm/helm-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/helm/helm-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "gh",
        name: "gh-compact",
        manifest: include_str!("../embedded/gh/gh-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/gh/gh-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "make",
        name: "make-compact",
        manifest: include_str!("../embedded/make/make-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/make/make-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "curl",
        name: "curl-compact",
        manifest: include_str!("../embedded/curl/curl-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/curl/curl-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "podman",
        name: "podman-compact",
        manifest: include_str!("../embedded/podman/podman-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/podman/podman-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "ansible",
        name: "ansible-compact",
        manifest: include_str!("../embedded/ansible/ansible-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/ansible/ansible-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "dotnet",
        name: "dotnet-compact",
        manifest: include_str!("../embedded/dotnet/dotnet-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/dotnet/dotnet-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "rustup",
        name: "rustup-compact",
        manifest: include_str!("../embedded/rustup/rustup-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/rustup/rustup-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "bun",
        name: "bun-compact",
        manifest: include_str!("../embedded/bun/bun-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/bun/bun-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "mvn",
        name: "mvn-compact",
        manifest: include_str!("../embedded/mvn/mvn-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/mvn/mvn-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "flutter",
        name: "flutter-compact",
        manifest: include_str!("../embedded/flutter/flutter-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/flutter/flutter-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "just",
        name: "just-compact",
        manifest: include_str!("../embedded/just/just-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/just/just-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "sops",
        name: "sops-compact",
        manifest: include_str!("../embedded/sops/sops-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/sops/sops-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "act",
        name: "act-compact",
        manifest: include_str!("../embedded/act/act-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/act/act-compact/filter.lf"),
    },
    EmbeddedPlugin {
        category: "deno",
        name: "deno-compact",
        manifest: include_str!("../embedded/deno/deno-compact/lowfat.toml"),
        filter_lf: include_str!("../embedded/deno/deno-compact/filter.lf"),
    },
];
