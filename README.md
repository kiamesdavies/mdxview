# mdxview

[![Node.js >= 20](https://img.shields.io/badge/node-%3E%3D20-24837B?style=flat-square)](https://nodejs.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-5E409D?style=flat-square)](LICENSE)
[![MDX v3](https://img.shields.io/badge/MDX-v3-205EA6?style=flat-square)](https://mdxjs.com/)
[![Theme: Starlight Flexoki](https://img.shields.io/badge/theme-Starlight%20Flexoki-BC5215?style=flat-square)](https://delucis.github.io/starlight-theme-flexoki/)

**Zero-config local browser preview for `.mdx` and `.md` files and directories.**

Point `mdxview` at a single file, a set of files, or a directory and get an instant **Starlight Flexoki** documentation reader with built-in MDX components, crisp **Mermaid** and **D2** diagrams, Expressive Code blocks, an auto-folding file sidebar, sticky table of contents, and heading-anchored live HMR reload. No project scaffolding, no Astro/Next config, and no hardcoded inline styling inside your `.mdx` files.

---

## Why `mdxview`?

- Plain Markdown previewers (like macOS QuickLook `QLMarkdown`, `grip`, or `markserv`) cannot execute MDX v3 JSX, turning `<Tabs>`, `<Steps>`, `<CardGrid>`, and `<Aside>` into broken raw text.
- Full documentation frameworks (Astro Starlight, Fumadocs, Docusaurus) require creating a site project before you can view a single `.mdx` spec or RFC sitting in a repo.
- `mdxview` bridges the gap: point one CLI command at any local `.mdx` or `.md` file or folder and preview it immediately with the full Starlight Flexoki visual system.

---

## Features

| Area | What you get out of the box |
|---|---|
| **Starlight Flexoki theme** | Warm paper light mode (`#FFFCF0`), deep ink dark mode (`#100F0F`), and 5 switchable Flexoki printing-ink accent swatches (`Cyan`, `Purple`, `Blue`, `Orange`, `Green`). |
| **Zero-import MDX components** | Every `.mdx` file automatically receives Starlight components (`<Aside>`, `:::directives`, `<Tabs>`, `<Steps>`, `<CardGrid>`, `<Card>`, `<LinkCard>`, `<LinkButton>`, `<FileTree>`, `<Badge>`, `<Details>`) plus technical data primitives (`<MetricGrid>`, `<MetricBars>`, `<KeyAnatomy>`). |
| **Expressive Code blocks** | Syntax highlighting (`highlight.js`), copy button, editor title frames (`title="config.json"`), terminal frames (`bash` / `frame="terminal"`), line marks (`{2,5-7}`), and inline diffs (`ins={3}` / `del={1}`). |
| **Crisp diagrams + lightbox** | Synchronous `beautiful-mermaid` SVG rendering (orthogonal 90-degree routing, live Flexoki light/dark palettes, `Modern`/`Classic` toggle, Source view, zoomable lightbox) plus native `d2` blocks (with `Sketch` mode when the `d2` CLI is installed). |
| **Live HMR that holds your place** | Inode-safe live reload on save (handles macOS/editor atomic temp-and-rename saves), **heading-anchored scroll restoration** (stays locked to the section you are reading even when lines are inserted above), and persisted `<Details>` and `<Tabs>` state across saves. |
| **Smart navigation** | Auto-folding left sidebar folders with file-count pills (only the active file's folder chain opens automatically), instant file filter, sticky right-hand TOC with scroll spy, frontmatter Metadata drawer, Raw Source toggle, and clickable relative links across your git repo. |
| **Bundled AI Agent Skill** | Includes [`skills/scannable-mdx/SKILL.md`](skills/scannable-mdx/SKILL.md) so coding agents (Claude Code, Antigravity, Codex, Cursor, etc.) write clean, structured MDX v3 with zero inline theming. |

---

## Quick Start

Requires **Node.js 20+**.

```bash
git clone https://github.com/kiamesdavies/mdxview.git
cd mdxview
npm install          # or: pnpm install
npm link             # optional: exposes `mdxview` globally (or: pnpm link --global)
```

*(Note for `pnpm` v10: if `esbuild` postinstall scripts are blocked, run `pnpm rebuild esbuild`.)*

*(Optional)* For ` ```d2 ` diagram blocks, install the [D2 CLI](https://d2lang.com/) (for example `brew install d2` on macOS). All ` ```mermaid ` diagrams work out of the box with zero extra binaries.

---

## CLI Usage

```bash
# Single file (Files sidebar shows only that file; ../ relative links still resolve)
mdxview ./docs/architecture.mdx

# Multiple specific files
mdxview ./docs/api.mdx ./docs/security.mdx

# Browse an entire directory tree (subfolders auto-fold with file counts)
mdxview ./docs

# Browse only top-level .mdx files (hide sibling .md files and subfolders)
mdxview ./docs --mdx-only --shallow

# Custom port, without opening a browser tab automatically
mdxview ./docs/architecture.mdx --port 4200 --no-open
```

### CLI Options

| Option | Default | Description |
|---|---|---|
| `-p, --port <number>` | `4173` | Port to listen on (auto-increments if busy) |
| `-H, --host <host>` | `127.0.0.1` | Host interface to bind |
| `--mdx-only` | `false` | In directory mode, list only `.mdx` files (hide `.md`) |
| `--shallow` | `false` | In directory mode, do not recurse into subdirectories |
| `--root <dir>` | nearest `.git` root | Root boundary used to resolve `../` relative links and assets |
| `--no-open` | `false` | Start the server without auto-opening a browser tab |
| `-v, --version` | | Print version |
| `-h, --help` | | Print help |

---

## Built-in Starlight Flexoki MDX Components

Every `.mdx` document receives these components globally with **zero imports and zero inline styles**.

### Asides & Starlight Directives

Use `<Aside type="note | tip | caution | danger" title="...">` or Markdown container directives:

```mdx
:::tip[Keyboard Shortcut]
Press `Esc` to close the expanded diagram lightbox.
:::

<Aside type="caution" title="Breaking Change">
Legacy tokens expire after 24 hours.
</Aside>
```

Plain `.md` GitHub alerts (`> [!NOTE]`, `> [!TIP]`, `> [!IMPORTANT]`, `> [!WARNING]`, `> [!CAUTION]`) are also converted automatically into Flexoki Asides.

### Expressive Code Blocks

````mdx
```json title="config.json (production defaults)" {3} ins={4} del={2}
{
  "timeoutMs": 5000,
  "maxRetries": 5,
  "backoff": "exponential"
}
```
````

Fenced `bash`, `sh`, `zsh`, `shell`, and `console` blocks (or any fence with `frame="terminal"`) automatically render inside a terminal frame.

### Tabs, Steps, Cards, File Trees, Badges & Drawers

```mdx
<Tabs syncKey="mode">
<TabItem label="Production">

Runs across 3 availability zones with mutual TLS.

</TabItem>
<TabItem label="Local">

Runs on `127.0.0.1` backed by local SQLite.

</TabItem>
</Tabs>

<Steps>

1. **Authenticate:** Verify caller identity and derive tenant scope.
2. **Commit:** Write deduplication and event rows in one atomic transaction.

</Steps>

<CardGrid cols={2}>
<Card title="Architecture" icon="layers" badge="§1" variant="note" href="#1-architecture">

Jump straight to system boundaries and deployment topology.

</Card>
<LinkCard title="Security Model" description="Threat model and isolation controls." href="./security.mdx" />
</CardGrid>

<FileTree>

- service/
  - **config.json**
  - `storage/{tenant_id}/`
    - state.db

</FileTree>

<Details summary="Edge Cases" badge="Reference" variant="neutral">

Detailed protocol edge cases stay tucked cleanly out of the main flow.

</Details>
```

### Technical Data Primitives (`<MetricGrid>`, `<MetricBars>`, `<KeyAnatomy>`)

```mdx
<MetricGrid>
  <Metric label="Cold Start (p95)" value="79 ms" target="≤ 100 ms" status="Met" variant="success" note="Single-node baseline." />
  <Metric label="Duplicate Writes" value="0 / 10,000" target="0" status="Met" variant="success" note="Under injected crashes." />
</MetricGrid>

<MetricBars title="Latency Budget (p95)" subtitle="Measured vs 100 ms ceiling">
  <BarRow label="Edge rate check" value="1.5 ms" pct={2} variant="success" />
  <BarRow label="WAL commit" value="5.8 ms" pct={6} variant="note" />
  <BarRow label="End-to-end ceiling" value="100 ms" pct={100} variant="danger" />
</MetricBars>

<KeyAnatomy
  title="Composite Routing Key"
  parts={[
    { owner: "Edge", field: "env", example: "prod", variant: "note" },
    { owner: "Edge", field: "tenant_id", example: "org_42", variant: "tip" },
    { owner: "Service", field: "entity_id", example: "ord_9f1a", variant: "success" },
  ]}
  caption="Every storage partition derives its prefix at the boundary."
/>
```

### Diagrams (`mermaid` & `d2`)

Fenced `mermaid` blocks render synchronously via `beautiful-mermaid` with live Flexoki light/dark palettes, a `Modern`/`Classic` engine toggle, raw `Source` view, `Copy`, and a zoomable `Expand` lightbox. Fenced `d2` blocks render through the local `d2` CLI with a `Sketch` toggle and lightbox.

---

## Using with AI Coding Agents (`scannable-mdx` Skill)

This repository bundles the [`scannable-mdx`](skills/scannable-mdx/SKILL.md) skill following the [Agent Skills](https://agentskills.io/) specification so your coding agent writes clean, structured MDX v3 with zero inline theming or MDX syntax bugs.

### Install the skill

```bash
# Standard Agent Skills / Antigravity / Codex global path
mkdir -p ~/.agents/skills
cp -R skills/scannable-mdx ~/.agents/skills/scannable-mdx

# Claude Code (symlink so both stay in sync)
mkdir -p ~/.claude/skills
ln -sfn ~/.agents/skills/scannable-mdx ~/.claude/skills/scannable-mdx
```

### Showcase prompt for your AI agent

Once installed, try pasting this prompt to your AI agent:

> Read the `scannable-mdx` skill and generate a comprehensive, 600+ line `.mdx` technical reference guide on a topic I am interested in, using the full Starlight Flexoki element set (`<Aside>`, `<MetricGrid>`, `<CardGrid>`, `<KeyAnatomy>`, `<MetricBars>`, `<Tabs syncKey>`, `<Steps>`, Expressive Code blocks with diffs, `<FileTree>`, `<Badge>`, `<Details>`, and 3+ Mermaid diagrams with zero inline theming). Then launch `mdxview` on the file so I can explore it in my browser.

---

## Programmatic Node API

`mdxview` can also be embedded in custom dev scripts or tools:

```js
import { startMdxView, createMdxViewServer } from 'mdxview';

// Start and open the browser
const instance = await startMdxView({
  target: './docs/architecture.mdx',
  port: 4173,
  open: true,
});

console.log(`Previewing at ${instance.url}`);

// Or create a server for a filtered directory without opening a browser
const server = await createMdxViewServer({
  target: './docs',
  mdxOnly: true,
  recursive: false,
  port: 4174,
});

// Later:
await server.close();
```

---

## License

[MIT](LICENSE)
