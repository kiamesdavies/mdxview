---
name: scannable-mdx
description: >-
  Write and structure MDX v3 technical documents using the full Starlight Flexoki MDX element set (Asides and
  :::directives, Expressive Code blocks with editor/terminal frames and line diffs, Tabs with syncKey, Steps,
  CardGrid/Card/LinkCard/LinkButton, FileTree, Badge, Details, MetricGrid, MetricBars, KeyAnatomy, beautiful-mermaid,
  and D2 diagrams) with zero inline hardcoded theming. Built for both human readers (via mdxview or Starlight) and
  coding agents (YAML frontmatter, single canonical home per topic, stable anchors). Trigger whenever authoring or
  converting dense specs, architectural guidelines, RFCs, guides, or system designs into .mdx.
---

# Scannable MDX (`scannable-mdx`)

Turn dense technical or domain documents into structured MDX v3 that renders like a published Starlight Flexoki documentation page in `mdxview` (or Astro Starlight) while staying clean, concise, and machine-readable for coding agents.

**Hard rule: never hardcode theming or component definitions inside an `.mdx` file.** Never write `export const TONES = ...`, inline hex palettes, `style={{ ... }}`, or copy-pasted React helper definitions at the top of a document. All visual styling belongs to the shared Starlight Flexoki theme in `mdxview`. Every `.mdx` file stays pure frontmatter, prose, data, and standard semantic tags.

---

## When to use `.mdx` vs plain `.md`

| Format | Use when | Avoid when |
|---|---|---|
| **Scannable MDX (`.mdx`)** | Dense architecture docs, RFCs, deep technical guides, system specs, and multi-mode docs viewed in `mdxview` or Starlight, where tabs, steps, editor-framed code, file trees, KPI grids, collapsible drawers, and rich diagrams carry real clarity. | The file must render directly in GitHub, Slack, Notion, or plain Markdown viewers with no MDX compiler. |
| **Plain Markdown (`.md`)** | Portable memos, short READMEs, and repo notes that must work as plain Markdown everywhere. | A document has outgrown flat tables and walls of text, or repeats the same mechanisms across multiple sections. |

When converting an existing `.md` to `.mdx`, keep the original `.md` intact unless the user asks to retire or replace it and update repository links.

---

## Complete MDX Element Catalogue (Starlight Flexoki + `mdxview`)

Every element below is injected globally by `mdxview` (no imports needed) and styled natively by the Starlight Flexoki light/dark palette (`#FFFCF0` paper / `#100F0F` ink, plus 5 switchable printing-ink accents):

### 1. Asides & directives (`<Aside>` or `:::note`)
Use for executive summaries, caveats, warnings, and rejected options. Reserve plain Markdown blockquotes (`>`) strictly for verbatim quotes. Supports nested code blocks, lists, and tables.

| Type | Colour role | Use for |
|---|---|---|
| `note` | Blue | Executive summaries, context, considered-and-dropped alternatives. |
| `tip` | Purple | Reusable rules of thumb, measurement caveats, shortcuts. |
| `caution` | Orange | Open decisions, unbuilt gaps, soft limits, known trade-offs. |
| `danger` | Red | Hard security boundaries, irreversible config locks, data-loss traps. |

Both JSX (`<Aside type="caution" title="Open Decisions">`) and Starlight Markdown directives (`:::caution[Open Decisions]` ... `:::`) work identically.

### 2. Expressive Code blocks (editor frames, terminals, line diffs)
Always name the language (`ts`, `rust`, `go`, `python`, `json`, `http`, `sql`, `yaml`, `bash`). Use fence metadata whenever code illustrates a concrete file, command, wire request, or config diff:
- **Editor tab frame:** ```` ```json title="config.json (production defaults)" ````
- **Terminal frame:** ```` ```bash ```` (auto-framed as terminal) or `frame="terminal"`
- **Line highlights & diffs:** `{2,5-7}` or `mark={3}` for emphasis, `ins={4}` for added lines (`+`), `del={2}` for removed lines (`-`).

### 3. Interactive tabs (`<Tabs syncKey="...">` + `<TabItem label="...">`)
Use for mutually exclusive views of the same concept: **Production vs Local** (`syncKey="mode"`), **REST vs gRPC** (`syncKey="protocol"`), or **TypeScript vs Python** (`syncKey="lang"`). Matching `syncKey` tabs stay synchronised across the whole page and persist via `localStorage`.
- **Anchor rule:** Never place headings that links target (`#anchor`) inside inactive `<TabItem>` panels, because unmounted tabs are not in the DOM until clicked.

### 4. Numbered flows (`<Steps>`)
Wrap any ordered Markdown list (`1. ... 2. ...`) in `<Steps>` to render a vertical numbered timeline for bootstrap flows, request lifecycles, pipelines, and multi-hop protocols.

### 5. Cards, link cards & link buttons (`<CardGrid>`, `<Card>`, `<LinkCard>`, `<LinkButton>`)
- `<CardGrid cols={2 | 3} stagger>` arranges cards cleanly.
- `<Card title="..." icon="layers | shield | terminal | book | check | rocket | setting | server" badge="..." href="#...">` groups scannable summaries. Always pass `href` when a card points to a section.
- `<LinkCard title="..." description="..." href="..." />` creates compact clickable jump cards for companion docs or next reading.
- `<LinkButton href="..." variant="primary | secondary | minimal">` for primary jump actions.

### 6. File trees (`<FileTree>`)
Wrap a nested Markdown bullet list in `<FileTree>` to show repository layouts, compiled outputs, or storage hierarchies. Wrap key paths in `**bold**` to highlight them. Always wrap path templates containing `{var}` in backticks (for example ``- `releases/{org}/{pkg}/` ``); bare `{org}` compiles as a JavaScript expression in MDX and throws `ReferenceError` at render time.

### 7. Badges (`<Badge>`)
`<Badge text="Verified" variant="success" />`: variants are `default`, `note`, `tip`, `caution`, `danger`, `success`, and `neutral`; sizes are `small` (default), `medium`, and `large`. Use inside table cells, headings, and card headers instead of raw ALL-CAPS status text.

### 8. Collapsible drawers (`<Details>` or native `<details>`)
`<Details summary="..." badge="..." variant="note | success | caution | neutral" defaultOpen={false}>`: use for deep-dive edge cases lifted out of wide tables, reference appendices, 10+ row verification checklists, and chronological changelogs. Never hide open action items inside a closed drawer (set `defaultOpen={true}` for active checklists).

### 9. Technical data primitives (`<MetricGrid>`, `<MetricBars>`, `<KeyAnatomy>`)
- **`<MetricGrid>` + `<Metric label value target status variant note />`:** Top KPI dashboard. Use an **even count** (`4`, `6`, or `8` cards) so grids stay balanced with no orphan row.
- **`<MetricBars title subtitle>` + `<BarRow label value pct variant note />`:** Visual latency budgets, cost breakdowns, throughput comparisons, and before/after experiment ratios.
- **`<KeyAnatomy title parts={[{ owner, field, example, variant }]} caption />`:** Segmented visual ribbon for multi-part keys, packet headers, tokens, URIs, and routing envelopes.

### 10. Diagrams (`beautiful-mermaid` & `d2`)
- **` ```mermaid `** renders synchronously via `beautiful-mermaid` with orthogonal 90-degree routing, live Flexoki light/dark palettes, a `Classic`/`Modern` toggle, and a zoomable lightbox.
- **` ```d2 `** renders via local `d2` CLI (with a `Sketch` hand-drawn toggle and lightbox), suited for deeply nested cloud topologies and native `sql_table` schemas.
- **Mermaid `sequenceDiagram` trap:** Never put semicolons (`;`) inside `sequenceDiagram` notes or message labels (Mermaid v11 parses `;` as a statement separator). Use commas instead. Quote `flowchart` labels with parentheses or colons, use `\n` for line breaks (no raw `<br/>`), and write a 1-sentence italic caption beneath every diagram.

---

## Document Structure & Anti-Repetition Rules

1. **Machine-readable YAML frontmatter first:** Include `title`, `slug`, `status`, `updated`, key metrics/targets, `open_decisions` (if any), and `related_docs`.
2. **Executive clarity before detail:** Order the document as: Executive `<Aside>` + `<MetricGrid>` + clickable `<CardGrid>` -> Canonical sections (`§1` to `§N`) -> Evidence / benchmarks -> Trade-offs, threat model & failure modes -> Verification scorecard -> Sources & next reading (`<LinkCard>`).
3. **Single canonical home per topic:** Explain every mechanism once in its authoritative section. Decision registers, risk tables, and changelogs link back to that section instead of repeating long specs.
4. **No wall-of-text table cells:** Keep table cells crisp (under ~250 characters). Put a 1-line summary in the table and lift detailed rules, schemas, or config examples into a `<Details>` drawer or titled code block directly underneath.
5. **Link every `§` bookmark:** Every card header with a target and every internal `§N` reference in prose must be a clickable `[§N](#anchor)` link. Keep heading slugs stable (note: `rehype-slug` turns ` & ` into `--`).

---

## Hard MDX v3 Syntax & Prose Rules

- **Escape MDX-sensitive characters in prose:** Never write raw `<`, `>`, `{`, `}` in Markdown prose or `<FileTree>` (MDX v3 parses them as JSX or JS expressions). Use Unicode (`≤`, `≥`, `⊆`, `→`, `↔`), backticks (`` `< 1 s` ``, `` `{ eventId }` ``, `` `releases/{org}/{pkg}/` ``), or plain words ("under 1 s"). Never write bare `<https://...>` autolinks; always use `[label](https://...)`.
- **Blank lines & column-0 Markdown inside JSX containers:** Always put a blank line right after an opening block tag (`<Aside>`, `<Card>`, `<TabItem>`, `<Steps>`, `<FileTree>`, `<Details>`) and right before its closing tag when Markdown sits inside, with inner Markdown flush-left at column 0.
- **Literal dollar signs:** If rendered with KaTeX elsewhere, escape dollars as `\$5` in prose; inside backticks write bare `$5` (`\$` inside backticks renders literally).
- **Clear prose:** Lead with what a thing is and what changes, define every term the first time, keep exact numbers, and avoid fluff or repetitive walls of text.

---

## Starter Skeleton

````mdx
---
title: "Subsystem Name: Technical Guide"
slug: subsystem-name
status: reference-guide
updated: 2026-12-20
key_targets:
  latency_p95: "≤ 100 ms"
  availability: "99.95%"
related_docs:
  - ./overview.mdx
---

# Subsystem Name: Technical Guide

<Aside type="note" title="Executive Summary">

**What it is:** One concrete sentence naming the system and its job.

**Why it matters:** The core problem solved and the primary trade-off.

**How to read this guide:** Jump straight to the section you need via the cards below, or read top-to-bottom.

</Aside>

### Key Numbers at a Glance

<MetricGrid>
  <Metric label="Cold Start (p95)" value="79 ms" target="≤ 100 ms" status="Met" variant="success" note="Single-node baseline." />
  <Metric label="Duplicate Writes" value="0 / 10,000" target="0" status="Met" variant="success" note="Under injected crashes." />
  <Metric label="Commit Latency (p95)" value="5.8 ms" target="≤ 10 ms" status="Met" variant="tip" note="Batched WAL transaction." />
  <Metric label="Peak Load Test" value="Pending" target="250 req/s" status="Open" variant="caution" note="Multi-node run next." />
</MetricGrid>

<CardGrid cols={3}>
<Card title="Architecture" icon="layers" badge="§1 to §2" variant="note" href="#1-system-boundary">

- [§1 System Boundary](#1-system-boundary): topology, auth, and routing.
- [§2 Core Protocol](#2-core-protocol): wire contract and state transitions.

</Card>
<Card title="Evidence" icon="check" badge="§3" variant="success" href="#3-benchmarks">

- [§3 Benchmarks](#3-benchmarks): measured latency budgets and pass bars.

</Card>
<Card title="Guardrails" icon="shield" badge="§4" variant="caution" href="#4-failure-modes">

- [§4 Failure Modes](#4-failure-modes): fault handling and scorecard.

</Card>
</CardGrid>

---

## 1. System Boundary

```mermaid
flowchart TB
    IN["Caller / Client"] -->|"verified request"| SVC["Core Service"]
    SVC -->|"fenced commit"| DB[("Durable Store")]
```

*One plain sentence stating what this diagram proves.*

<KeyAnatomy
  title="Composite Routing Key Anatomy"
  parts={[
    { owner: "Edge", field: "env", example: "prod", variant: "note" },
    { owner: "Edge", field: "tenant_id", example: "org_42", variant: "tip" },
    { owner: "Service", field: "entity_id", example: "ord_9f1a", variant: "success" },
  ]}
  caption="Every storage partition derives its prefix at the boundary."
/>

<Tabs syncKey="mode">
<TabItem label="Production">

Multi-zone cluster topology with mutual TLS and horizontal autoscaling.

</TabItem>
<TabItem label="Local">

Single-machine developer profile on `127.0.0.1` with SQLite.

</TabItem>
</Tabs>

<Steps>

1. **Authenticate:** Verify caller identity and derive tenant prefix.
2. **Persist:** Commit deduplication and log rows atomically before answering.

</Steps>

```json title="config.json (runtime defaults)" {3}
{
  "retry": {
    "maxAttempts": 5,
    "backoffMs": 200
  }
}
```

<FileTree>

- service/
  - **config.json**
  - `storage/{tenant_id}/`
    - state.db

</FileTree>

<Details summary="Deep-Dive Edge Cases" badge="Reference" variant="neutral">

Protocol edge cases live here so the main reading flow stays crisp.

</Details>
````

---

## Preview & Pre-Finish Gate

Preview locally with `mdxview` (Starlight Flexoki theme, `beautiful-mermaid`, `d2`, auto-folding sidebar, and heading-anchored live HMR):

```bash
mdxview path/to/doc.mdx
```

Before finishing, verify every box:

- [ ] Zero inline theme definitions (`export const TONES`, hardcoded hex styles, `style={{}}`) inside the `.mdx` file.
- [ ] YAML frontmatter parses cleanly and indexes title, status, targets, and related docs.
- [ ] Standard Starlight Flexoki MDX elements (`<Aside>`, `<Tabs>`, `<Steps>`, `<CardGrid>`/`<Card>`/`<LinkCard>`, `<FileTree>`, `<Badge>`, `<Details>`, `<MetricGrid>`, `<MetricBars>`, `<KeyAnatomy>`, titled Expressive Code blocks) replace prose walls and flat lists.
- [ ] Zero unescaped `<`, `>`, `{`, `}` (including `{var}` inside `<FileTree>`) or bare `<https://...>` autolinks in prose; blank lines and column-0 Markdown inside every JSX block.
- [ ] Every card `href` and every internal `§N` bookmark links to a real visible heading (never inside an inactive `<TabItem>`).
- [ ] Even KPI card count (`4`, `6`, `8`); zero `;` in Mermaid `sequenceDiagram` labels; zero HTML tags (`<br/>`) in Mermaid blocks.
- [ ] Opened and verified in `mdxview` with `0` compile errors, `0` React runtime errors (including inside secondary tabs), and `0` diagram render errors.
