import { readFileSync } from 'node:fs';
import { basename, extname } from 'node:path';
import { compile } from '@mdx-js/mdx';
import remarkDirective from 'remark-directive';
import remarkGfm from 'remark-gfm';
import rehypeSlug from 'rehype-slug';
import { parse as parseYaml } from 'yaml';

/**
 * Extract leading YAML frontmatter if present.
 */
export function splitFrontmatter(raw) {
  const match = raw.match(/^---\r?\n([\s\S]*?)\r?\n---\r?\n?/);
  if (!match) {
    return { frontmatter: null, body: raw, frontmatterLines: 0 };
  }
  let frontmatter = null;
  try {
    frontmatter = parseYaml(match[1]);
  } catch {
    frontmatter = { _parseError: 'Invalid YAML frontmatter' };
  }
  const frontmatterLines = match[0].split(/\r?\n/).length - 1;
  return {
    frontmatter,
    body: raw.slice(match[0].length),
    frontmatterLines,
  };
}

function mdastText(node) {
  if (!node) return '';
  if (typeof node.value === 'string') return node.value;
  if (Array.isArray(node.children)) return node.children.map(mdastText).join('');
  return '';
}

/**
 * Remark plugin: supports Starlight container directives:
 *   :::note[Optional Title]
 *   :::tip
 *   :::caution
 *   :::danger
 * Renders through the shared Starlight Flexoki <Aside> component.
 */
function remarkStarlightAsides() {
  const KINDS = new Set(['note', 'tip', 'caution', 'danger']);

  function visit(node) {
    if (!node || !Array.isArray(node.children)) return;
    for (const child of node.children) {
      if (child.type === 'containerDirective' && KINDS.has(String(child.name || '').toLowerCase())) {
        const kind = child.name.toLowerCase();
        let title = '';
        if (child.children?.[0]?.data?.directiveLabel) {
          title = mdastText(child.children[0]).trim();
          child.children.shift();
        }
        child.data = child.data || {};
        child.data.hName = 'aside';
        child.data.hProperties = {
          className: ['sl-aside', `sl-aside--${kind}`],
          'data-aside-type': kind,
          'data-aside-title': title,
        };
      }
      visit(child);
    }
  }

  return (tree) => visit(tree);
}

/**
 * Remark plugin: converts GitHub alert blockquotes (> [!IMPORTANT], > [!NOTE],
 * > [!TIP], > [!WARNING], > [!CAUTION]) in plain .md files into Starlight Asides.
 */
function remarkGithubAlerts() {
  const ALERT_RE = /^\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*/i;
  const KIND_MAP = {
    note: 'note',
    important: 'note',
    tip: 'tip',
    warning: 'caution',
    caution: 'danger',
  };
  const TITLE_MAP = {
    note: 'Note',
    important: 'Important',
    tip: 'Tip',
    warning: 'Warning',
    caution: 'Caution',
  };

  function visit(node) {
    if (!node || !Array.isArray(node.children)) return;
    for (const child of node.children) {
      if (child.type === 'blockquote' && child.children?.length) {
        const firstPara = child.children[0];
        if (firstPara?.type === 'paragraph' && firstPara.children?.length) {
          const firstText = firstPara.children[0];
          if (firstText?.type === 'text') {
            const m = firstText.value.match(ALERT_RE);
            if (m) {
              const rawKind = m[1].toLowerCase();
              const kind = KIND_MAP[rawKind] || 'note';
              firstText.value = firstText.value.slice(m[0].length).replace(/^\r?\n/, '');
              if (!firstText.value && firstPara.children.length > 1 && firstPara.children[1].type === 'break') {
                firstPara.children.splice(0, 2);
              } else if (!firstText.value) {
                firstPara.children.shift();
              }
              if (firstPara.children.length === 0) {
                child.children.shift();
              }
              child.data = child.data || {};
              child.data.hName = 'aside';
              child.data.hProperties = {
                className: ['sl-aside', `sl-aside--${kind}`],
                'data-aside-type': kind,
                'data-aside-title': TITLE_MAP[rawKind] || 'Note',
              };
            }
          }
        }
      }
      visit(child);
    }
  }

  return (tree) => visit(tree);
}

/**
 * Rehype plugin: copies fenced code block meta strings (title="...", frame="terminal",
 * {1,3-5}, ins={2}, del={4}) onto `data-meta` so <CodeBlock> can render Expressive Code frames.
 */
function rehypeCodeMeta() {
  function walk(node) {
    if (!node) return;
    if (node.type === 'element' && node.tagName === 'code' && node.data?.meta) {
      node.properties = node.properties || {};
      node.properties['data-meta'] = String(node.data.meta);
    }
    if (Array.isArray(node.children)) {
      for (const c of node.children) walk(c);
    }
  }
  return (tree) => walk(tree);
}

function hastText(node) {
  if (!node) return '';
  if (node.type === 'text') return node.value || '';
  if (Array.isArray(node.children)) return node.children.map(hastText).join('');
  return '';
}

function createHeadingCollector(headings) {
  return () => (tree) => {
    function walk(node) {
      if (!node) return;
      if (node.type === 'element' && /^h[1-4]$/.test(node.tagName)) {
        const depth = Number(node.tagName[1]);
        const id = node.properties?.id || '';
        const text = hastText(node).trim();
        if (text) {
          headings.push({ depth, id, text });
        }
      }
      if (Array.isArray(node.children)) {
        for (const c of node.children) walk(c);
      }
    }
    walk(tree);
  };
}

/**
 * Compile a local .mdx or .md file into an executable ESM module string
 * exporting `default` (the React component) and `__mdxviewMeta`.
 */
export async function compileDocument(absPath, relPath) {
  const raw = readFileSync(absPath, 'utf8');
  const ext = extname(absPath).toLowerCase();
  const format = ext === '.mdx' ? 'mdx' : 'md';
  const lineCount = raw.split(/\r?\n/).length;
  const { frontmatter, body, frontmatterLines } = splitFrontmatter(raw);
  const headings = [];

  try {
    const remarkPlugins =
      format === 'md'
        ? [remarkGfm, remarkDirective, remarkStarlightAsides, remarkGithubAlerts]
        : [remarkGfm, remarkDirective, remarkStarlightAsides];

    const compiled = await compile(body, {
      format,
      remarkPlugins,
      rehypePlugins: [rehypeSlug, rehypeCodeMeta, createHeadingCollector(headings)],
      development: false,
      jsx: false,
      jsxImportSource: 'react',
    });

    const firstH1 = headings.find((h) => h.depth === 1)?.text;
    const title =
      (frontmatter && typeof frontmatter.title === 'string' && frontmatter.title) ||
      firstH1 ||
      basename(absPath);

    const meta = {
      title,
      relPath,
      format,
      frontmatter,
      headings,
      byteLength: Buffer.byteLength(raw, 'utf8'),
      lineCount,
    };

    return `${String(compiled)}\nexport const __mdxviewMeta = ${JSON.stringify(meta)};\nexport const __mdxviewError = null;\n`;
  } catch (err) {
    const errLine = typeof err.line === 'number' ? err.line + frontmatterLines : null;
    const errCol = typeof err.column === 'number' ? err.column : null;
    const rawLines = raw.split(/\r?\n/);
    let snippet = '';
    if (errLine && errLine >= 1 && errLine <= rawLines.length) {
      const start = Math.max(0, errLine - 4);
      const end = Math.min(rawLines.length, errLine + 3);
      snippet = rawLines
        .slice(start, end)
        .map((line, i) => {
          const ln = start + i + 1;
          const marker = ln === errLine ? '>' : ' ';
          return `${marker} ${String(ln).padStart(4)} | ${line}`;
        })
        .join('\n');
    }

    const payload = {
      message: err.reason || err.message || String(err),
      line: errLine,
      column: errCol,
      snippet,
      relPath,
      format,
    };

    return `export default function MdxViewErrorStub() { return null; }\nexport const __mdxviewMeta = ${JSON.stringify({
      title: basename(absPath),
      relPath,
      format,
      frontmatter,
      headings: [],
      byteLength: Buffer.byteLength(raw, 'utf8'),
      lineCount,
    })};\nexport const __mdxviewError = ${JSON.stringify(payload)};\n`;
  }
}
