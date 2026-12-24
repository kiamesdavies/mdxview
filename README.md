<div align="center">

# mdxview

**Preview local `.mdx` and `.md` files like a published documentation site**

Zero-config, Starlight Flexoki themed, heading-anchored live HMR. Built for humans and AI coding agents.

![Plain Markdown previewer versus mdxview Starlight Flexoki rendering](assets/md-vs-mdx.svg)

[![Node.js >= 20](https://img.shields.io/badge/node-%3E%3D20-24837B?style=flat-square)](https://nodejs.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-5E409D?style=flat-square)](LICENSE)
[![MDX v3](https://img.shields.io/badge/MDX-v3-205EA6?style=flat-square)](https://mdxjs.com/)
[![Release](https://img.shields.io/github/v/release/kiamesdavies/mdxview?style=flat-square&color=BC5215)](https://github.com/kiamesdavies/mdxview/releases)

[**How to Use It**](#how-to-use-it) · [**MDX vs Markdown**](#mdx-vs-markdown) · [**Built-in Components**](#built-in-components) · [**AI Agent Skill**](#ai-agent-skill)

</div>

---

## MDX vs Markdown

| Capability | Plain Markdown (`.md`) | MDX in `mdxview` (`.mdx`) |
|---|---|---|
| **Visual hierarchy** | One flat monochrome column (an unformatted newspaper wall of text) | 3-pane Starlight Flexoki reader with light/dark modes, 5 ink accents, and sticky TOC |
| **Structured UI** | Bullet lists and blockquotes only; raw JSX renders as broken text | Zero-import `<Aside>`, `:::directives`, `<MetricGrid>`, `<CardGrid>`, `<Steps>`, `<Tabs>`, `<FileTree>`, `<Badge>`, `<Details>`, `<MetricBars>`, `<KeyAnatomy>` |
| **Diagrams** | Often unrendered fenced text (` ```mermaid `) or cramped static exports | Synchronous `beautiful-mermaid` orthogonal SVGs (`Modern`/`Classic`, `Source`, zoom lightbox) plus native `d2` (`Sketch` mode) |
| **Code blocks** | Plain monospace boxes with no file context or diff markers | Expressive Code frames with `title="file"`, terminal frames, Copy button, `{mark}` highlights, and `ins`/`del` diffs |
| **Multi-mode specs** | Repeats sections for Production vs Local or REST vs gRPC | Synced `<Tabs syncKey="mode">` that update together across the whole page and persist across reloads |
| **Deep reference specs** | Overflowing tables or 800-line scrolling walls | Crisp summary tables paired with collapsible `<Details>` drawers that stay open on save |
| **Live editing** | Manual refresh or scroll jumps back to the top on reload | Inode-safe live HMR on save (handles atomic temp-and-rename saves) with **heading-anchored scroll lock** |
| **AI agent workflow** | Unstructured prose; agents scan whole files for targets or decisions | YAML frontmatter + clean semantic tags + bundled [`scannable-mdx`](skills/scannable-mdx/SKILL.md) skill with zero inline CSS |
| **Git ergonomics** | Plain text, clean diffs | Still plain text, clean diffs, zero throwaway HTML export step |

---

## Why I Built This

Long technical docs, architecture guidelines, and RFCs now serve two readers at once: **humans who need to scan and understand complex systems quickly**, and **AI coding agents that read, update, and verify those docs in Git**.

Plain Markdown is brilliant for short notes, but dense technical specs run straight into four walls:

- **Unreadable walls of text:** everything flattens into one monochrome column with wide tables and repeated sections.
- **Broken local previewers:** tools like macOS QuickLook (`QLMarkdown`), `grip`, and `markserv` cannot execute MDX JSX, so components render as raw broken text.
- **Heavyweight frameworks:** Astro Starlight, Docusaurus, and Fumadocs look great, yet require scaffolding and configuring an entire site project just to open a single local `.mdx` file.
- **Throwaway HTML exports:** converting `.md` to `.html` makes a doc prettier once, then breaks Git diffs and bloats coding-agent context.

I built `mdxview` to bridge that gap: point one zero-config CLI command at any local `.mdx` or `.md` file or directory and get a live **Starlight Flexoki** reader with zero inline theming inside your documents.

---

## Features

- **Starlight Flexoki theme:** warm paper light mode (`#FFFCF0`), deep ink dark mode (`#100F0F`), and 5 live Flexoki printing-ink accent swatches (`Cyan`, `Purple`, `Blue`, `Orange`, `Green`).
- **Zero-import MDX components:** Starlight components plus `<MetricGrid>`, `<MetricBars>`, and `<KeyAnatomy>` injected globally so every `.mdx` file stays pure content.
- **Expressive Code blocks:** syntax highlighting (`highlight.js`), editor title bars, terminal frames, Copy button, line marks (`{2,5-7}`), and inline diffs (`ins`/`del`).
- **Synchronous Mermaid + D2 diagrams:** `beautiful-mermaid` orthogonal SVGs with `Modern`/`Classic` toggle and zoomable lightbox, plus native `d2` CLI support with `Sketch` mode.
- **Heading-anchored live HMR:** inode-safe reload across macOS/editor atomic saves that locks onto the visible heading you are reading, even when hundreds of pixels are inserted above it.
- **Persisted UI state:** open `<Details>` drawers and active `<Tabs>` stay intact across live reloads.
- **Auto-folding sidebar:** folder segments start folded with file-count pills and automatically expand only the active file's path.
- **Bundled AI Agent Skill:** ships with [`skills/scannable-mdx/SKILL.md`](skills/scannable-mdx/SKILL.md) following the [Agent Skills](https://agentskills.io/) specification.

---

## How to Use It

### Installation

Requires **Node.js 20+**.

```bash
git clone https://github.com/kiamesdavies/mdxview.git
cd mdxview
npm install          # or: pnpm install
npm link             # optional: exposes `mdxview` globally (or: pnpm link --global)
```

If you use `pnpm` v10 and esbuild postinstall scripts are blocked, run `pnpm rebuild esbuild`.

*(Optional)* For ` ```d2 ` diagram blocks, install the [D2 CLI](https://d2lang.com/) (for example `brew install d2` on macOS). All ` ```mermaid ` diagrams work out of the box with zero extra binaries.

### Preview a Single File

```bash
mdxview ./docs/architecture.mdx
```

The **Files** sidebar lists only that single file (and watches only that file), while relative `../` links inside the document still resolve cleanly against your enclosing git repository root.

### Preview Selected Files

```bash
mdxview ./docs/api.mdx ./docs/security.mdx
```

Shows only the files you pass, with instant switching and live reload on every listed file.

### Browse a Directory Tree

```bash
# All .mdx and .md files under ./docs (subfolders auto-fold with file-count pills)
mdxview ./docs

# Only top-level .mdx files (hide sibling .md files and nested subfolders)
mdxview ./docs --mdx-only --shallow

# Custom port, without opening a browser tab automatically
mdxview ./docs --port 4200 --no-open
```

### CLI Options

| Option | Default | Description |
|---|---|---|
| `-p, --port <number>` | `4173` | Port to listen on (auto-increments if busy) |
| `-H, --host <host>` | `127.0.0.1` | Host interface to bind |
| `--mdx-only` | `false` | In directory mode, list only `.mdx` files (hide `.md`) |
| `--shallow` | `false` | In directory mode, do not recurse into subdirectories |
| `--root <dir>` | nearest `.git` root | Root boundary used to resolve `../` relative links and assets |
| `--no-open` | `false` | Start the server without opening a browser tab |
| `-v, --version` | | Print version |
| `-h, --help` | | Print help |

---

## Native Viewer (Preview)

[`rust/`](rust) holds a native version of the viewer. It shows the same pages with the same stylesheet, but turns each document into finished HTML itself, so there is no Vite, React or esbuild running behind the page.

```bash
npm install                                  # once: the build bundles beautiful-mermaid
cargo build --release --manifest-path rust/Cargo.toml
./rust/target/release/mdxview ./docs         # same options as the Node version
./rust/target/release/mdxview --html guide.mdx > guide.html   # one self-contained page
```

What differs from the Node version:

- **JavaScript in documents doesn't run.** Attributes take plain data, such as `cols={2}` or `parts={[{ owner: "app" }]}`. A computed value, an unknown component or an imported one is marked where it stands, and the rest of the page still renders.
- **Mermaid has one engine.** `beautiful-mermaid` draws each diagram once, in a short-lived Node process, and the result is kept on disk. Diagram types it can't draw show an error; there is no classic Mermaid fallback.
- **Raw HTML in `.md` files stays hidden**, as in the Node version.

To see any difference between the two viewers on your own files, run `node rust/scripts/compare.mjs <file ...>`. Tests: `cargo test --manifest-path rust/Cargo.toml`.

---

## Built-in Components

Every `.mdx` file automatically receives the full Starlight Flexoki component set with **zero imports and zero inline styles**.

### Asides & Directives

Use `<Aside type="note | tip | caution | danger" title="...">` or Starlight Markdown directives:

```mdx
:::tip[Keyboard Shortcut]
Press `Esc` to close the expanded diagram lightbox.
:::

<Aside type="caution" title="Breaking Change">
Legacy tokens expire after 24 hours.
</Aside>
```

Plain `.md` GitHub alerts (`> [!NOTE]`, `> [!TIP]`, `> [!IMPORTANT]`, `> [!WARNING]`, `> [!CAUTION]`) are converted into matching Flexoki Asides automatically.

### Expressive Code

````mdx
```json title="config.json (production defaults)" del={2} ins={3}
{
  "cacheTtlMs": 30000,
  "cacheTtlMs": 5000, "failClosed": true
}
```
````

Fenced `bash`, `sh`, `zsh`, `shell`, and `console` blocks (or any fence with `frame="terminal"`) automatically render in a terminal frame.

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

<Details summary="Protocol Edge Cases" badge="Reference" variant="neutral">

Deep reference details stay tucked cleanly out of the main reading flow.

</Details>
```

### Technical Data Primitives

```mdx
<MetricGrid>
  <Metric label="Cold Wake (p95)" value="79 ms" target="≤ 100 ms" status="Met" variant="success" note="Single-node baseline." />
  <Metric label="NVMe Cache Hit" value="0.87 ms" target="≤ 5 ms" status="Fast" variant="tip" note="Local pull-through cache." />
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

### Diagrams (Mermaid & D2)

Fenced `mermaid` blocks render synchronously via `beautiful-mermaid` using live Flexoki light/dark palettes, with a `Classic` fallback toggle, raw `Source` view, `Copy`, and a zoomable `Expand` lightbox. Fenced `d2` blocks render via the local `d2` CLI with a `Sketch` toggle and lightbox.

---

## AI Agent Skill

This repo bundles [`skills/scannable-mdx/SKILL.md`](skills/scannable-mdx/SKILL.md) so AI coding agents author clean, scannable MDX v3 documents using the full Starlight Flexoki element set with zero hardcoded styles or JSX pitfalls.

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

---

## Programmatic API

### `startMdxView(options)`

Starts the Vite preview server and opens the URL in your default browser (set `open: false` to disable).

```js
import { startMdxView } from 'mdxview';

const instance = await startMdxView({
  target: './docs/architecture.mdx',
  port: 4173,
  open: true,
});

console.log(`Previewing at ${instance.url}`);
```

### `createMdxViewServer(options)`

Creates and listens without opening a browser tab. Useful for scripts, tools, or custom dev workflows.

```js
import { createMdxViewServer } from 'mdxview';

const server = await createMdxViewServer({
  target: './docs',
  mdxOnly: true,
  recursive: false,
  port: 4174,
});

await server.close();
```

**Options:**

| Option | Type | Default | Description |
|---|---|---|---|
| `target` | `string` | `'.'` | File or directory path to preview |
| `targets` | `string[]` | `null` | Multiple file paths to preview |
| `root` | `string \| null` | nearest `.git` root | Sandbox root for resolving `../` links and local assets |
| `port` | `number` | `4173` | Starting port (auto-increments if occupied) |
| `host` | `string` | `'127.0.0.1'` | Host interface to bind |
| `mdxOnly` | `boolean` | `false` | Filter directory mode to `.mdx` files only |
| `recursive` | `boolean` | `true` | Recurse into subdirectories in directory mode |
| `open` | `boolean` | `true` | Auto-open the browser (`startMdxView` only) |

### `compileDocument(absPath, relPath)`

Compiles a single `.mdx` or `.md` file into an ESM React module string with extracted frontmatter and heading metadata.

---

## Attribution

- Theme inspired by [Starlight Theme Flexoki](https://delucis.github.io/starlight-theme-flexoki/) and Steph Ango's [Flexoki](https://stephango.com/flexoki) colour palette.
- Synchronous Mermaid SVG rendering powered by [beautiful-mermaid](https://github.com/lukilabs/beautiful-mermaid) by Craft.
- MDX compilation powered by [@mdx-js/mdx](https://mdxjs.com/), [Vite](https://vite.dev/), and optional [D2](https://d2lang.com/) diagrams.

---

## License

MIT. See [LICENSE](LICENSE) for details.

---

<div align="center">

Built by [James Akinniranye](https://github.com/kiamesdavies)

</div>
