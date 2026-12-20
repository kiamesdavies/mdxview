# mdxview

[![Node.js >= 20](https://img.shields.io/badge/node-%3E%3D20-24837B?style=flat-square)](https://nodejs.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-5E409D?style=flat-square)](LICENSE)
[![MDX v3](https://img.shields.io/badge/MDX-v3-205EA6?style=flat-square)](https://mdxjs.com/)
[![Theme: Starlight Flexoki](https://img.shields.io/badge/theme-Starlight%20Flexoki-BC5215?style=flat-square)](https://delucis.github.io/starlight-theme-flexoki/)

**Zero-config local browser preview for `.mdx` and `.md` files and directories, styled with the Starlight Flexoki theme.**

<p align="center">
  <img src="assets/md-vs-mdx.svg" alt="Plain Markdown previewer versus mdxview rendering MDX with the Starlight Flexoki theme" width="100%" />
</p>

---

## MDX (`mdxview`) vs Plain Markdown (`.md`)

| Capability | Plain Markdown (`.md`) | MDX in `mdxview` (`.mdx`) |
|---|---|---|
| **Visual hierarchy** | One long monochrome column (an unformatted newspaper wall of text) | 3-pane Starlight Flexoki reader with light/dark themes, 5 printing-ink accents, and sticky `On this page` TOC |
| **Structured components** | Flat bullet lists and blockquotes only; raw JSX tags render as broken text | Zero-import `<Aside>`, `:::directives`, `<MetricGrid>`, `<CardGrid>`, `<Steps>`, `<Tabs syncKey>`, `<FileTree>`, `<Badge>`, `<Details>`, `<MetricBars>`, `<KeyAnatomy>` |
| **Diagrams** | Often unrendered fenced text (` ```mermaid `) or cramped static images | Synchronous `beautiful-mermaid` orthogonal SVG (with `Modern`/`Classic`, `Source`, and zoomable lightbox) plus native `d2` (`Sketch` mode) |
| **Code blocks** | Plain monospace boxes with no file context or diff cues | Expressive Code blocks with editor title bars (`title="config.json"`), terminal frames, Copy button, line highlights (`{2,5-7}`), and `ins`/`del` diffs |
| **Multi-mode specs** | Repeats the same section twice for Production vs Local or REST vs gRPC | Interactive `<Tabs syncKey="mode">` that synchronise across the entire page and persist across reloads |
| **Dense reference detail** | Wide unreadable tables or 800-line scrolling walls | Crisp summary tables paired with collapsible `<Details>` drawers that stay open across saves |
| **Live editing experience** | Manual refresh or scroll jumps back to top on reload | Inode-safe live HMR on save (handles atomic temp-and-rename saves) with **heading-anchored scroll restoration** |
| **AI agent friendliness** | Unstructured prose; agents must scan whole files to find targets or decisions | YAML frontmatter + clean semantic tags + bundled [`scannable-mdx`](skills/scannable-mdx/SKILL.md) skill with zero inline CSS or theme boilerplate |
| **Portability in Git** | Plain text, diffs cleanly in Git | Still plain text, diffs cleanly in Git, zero HTML export step required |

---

## Why I Built This

Technical specifications, architecture guidelines, and RFCs have two audiences now: **humans who need to scan, understand, and review complex systems**, and **AI coding agents that read and maintain those docs in Git**.

Plain Markdown (`.md`) breaks down once a document grows past a couple hundred lines. Everything flattens into a wall of grey text, long tables overflow, diagrams stay trapped in text blocks, and comparing two deployment modes forces repetition. Converting `.md` into throwaway `.html` files makes docs nicer for humans to look at, but turns them into noisy, unmaintainable blobs that ruin Git diffs and waste agent context.

**MDX v3** solves the format problem: you keep clean, readable plain text in Git while gaining structured components (`<Tabs>`, `<Steps>`, `<CardGrid>`, `<MetricGrid>`, `<Aside>`, `<Details>`). The missing piece was a **local viewer**:

- Local previewers like macOS QuickLook (`QLMarkdown`), `grip`, and `markserv` only understand plain Markdown and break completely on MDX JSX.
- Full documentation frameworks like Astro Starlight, Docusaurus, and Fumadocs look great, but require scaffolding and configuring an entire web project just to read one `.mdx` file sitting in a folder.
- Defining custom styled React helpers inside every `.mdx` file defeats the point of clean documentation.

**`mdxview`** fills that gap: one zero-config CLI that points at any local `.mdx` or `.md` file or directory, injects the full **Starlight Flexoki** component set globally with zero inline styling in your documents, renders crisp Mermaid and D2 diagrams with a zoomable lightbox, and reloads live on save without losing your place.

---

## How to Use It

### 1. Install

Requires **Node.js 20+**.

```bash
git clone https://github.com/kiamesdavies/mdxview.git
cd mdxview
npm install          # or: pnpm install
npm link             # optional: exposes `mdxview` globally (or: pnpm link --global)
```

*(Note for `pnpm` v10: if `esbuild` postinstall scripts are blocked, run `pnpm rebuild esbuild`.)*

*(Optional)* For ` ```d2 ` diagram blocks, install the [D2 CLI](https://d2lang.com/) (for example `brew install d2` on macOS). All ` ```mermaid ` diagrams work out of the box with zero extra binaries.

### 2. Preview files or directories

```bash
# Preview a single file (Files sidebar lists only that file; ../ links still resolve)
mdxview ./docs/architecture.mdx

# Preview specific files only
mdxview ./docs/api.mdx ./docs/security.mdx

# Browse an entire directory tree (folders auto-fold with file-count pills)
mdxview ./docs

# Browse only top-level .mdx files (hide sibling .md files and subfolders)
mdxview ./docs --mdx-only --shallow

# Choose a custom port or skip auto-opening the browser
mdxview ./docs/architecture.mdx --port 4200 --no-open
```

### 3. CLI options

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

### 4. Write MDX with zero imports and zero inline styles

Every `.mdx` file automatically receives the full Starlight Flexoki component library globally:

- **Asides & directives:** `<Aside type="note | tip | caution | danger" title="...">` or `:::note[Title]` / `:::tip` / `:::caution` / `:::danger` (plus GitHub `> [!IMPORTANT]` alerts in `.md`).
- **Expressive Code blocks:** fenced code with `title="config.json"`, terminal frames (`bash` or `frame="terminal"`), line marks (`{2,5-7}` / `mark={3}`), and diffs (`ins={3}` / `del={1}`).
- **Tabs & Steps:** `<Tabs syncKey="...">` + `<TabItem label="...">` and `<Steps>` numbered timelines.
- **Cards & links:** `<CardGrid cols={2 | 3} stagger>`, `<Card title icon badge href>`, `<LinkCard title description href />`, and `<LinkButton href variant="primary | secondary | minimal">`.
- **File trees, badges & drawers:** `<FileTree>`, `<Badge text variant size />`, and `<Details summary badge defaultOpen>`.
- **Technical data primitives:** `<MetricGrid>` + `<Metric>`, `<MetricBars>` + `<BarRow>`, and `<KeyAnatomy>`.
- **Diagrams:** ` ```mermaid ` (`beautiful-mermaid` with `Modern`/`Classic`, `Source`, and zoomable lightbox) and ` ```d2 ` (`d2` CLI with `Sketch` mode and lightbox).

````mdx
---
title: "Edge Cache & Sync Gateway"
status: reference-guide
updated: 2026-12-20
---

# Edge Cache & Sync Gateway

<Aside type="note" title="Executive Summary">

Stateless edge checks auth, GCRA limits, and policy before routing events to durable per-actor SQLite logs.

</Aside>

<MetricGrid>
  <Metric label="Cold Wake (p95)" value="79 ms" target="≤ 100 ms" status="Met" variant="success" />
  <Metric label="NVMe Cache Hit" value="0.87 ms" target="≤ 5 ms" status="Fast" variant="tip" />
</MetricGrid>

```json title="config.json" del={2} ins={3}
{
  "cacheTtlMs": 30000,
  "cacheTtlMs": 5000, "failClosed": true
}
```
````

### 5. Use with AI coding agents (`scannable-mdx` skill)

This repository includes [`skills/scannable-mdx/SKILL.md`](skills/scannable-mdx/SKILL.md) following the [Agent Skills](https://agentskills.io/) specification so coding agents author clean, structured `.mdx` docs without inline theming or MDX syntax pitfalls.

```bash
# Standard Agent Skills / Antigravity / Codex global path
mkdir -p ~/.agents/skills
cp -R skills/scannable-mdx ~/.agents/skills/scannable-mdx

# Claude Code (symlink so both stay in sync)
mkdir -p ~/.claude/skills
ln -sfn ~/.agents/skills/scannable-mdx ~/.claude/skills/scannable-mdx
```

**Try this showcase prompt with your AI agent:**

> Read the `scannable-mdx` skill and generate a comprehensive, 600+ line `.mdx` technical reference guide on a topic I am interested in, using the full Starlight Flexoki element set (`<Aside>`, `<MetricGrid>`, `<CardGrid>`, `<KeyAnatomy>`, `<MetricBars>`, `<Tabs syncKey>`, `<Steps>`, Expressive Code blocks with diffs, `<FileTree>`, `<Badge>`, `<Details>`, and 3+ Mermaid diagrams with zero inline theming). Then launch `mdxview` on the file so I can explore it in my browser.

### 6. Programmatic Node API

```js
import { startMdxView, createMdxViewServer } from 'mdxview';

// Start and open in browser
const instance = await startMdxView({
  target: './docs/architecture.mdx',
  port: 4173,
  open: true,
});

// Or run a filtered directory server programmatically
const server = await createMdxViewServer({
  target: './docs',
  mdxOnly: true,
  recursive: false,
  port: 4174,
});

await server.close();
```

---

## License

[MIT](LICENSE)
