// Shows how the native viewer's page differs from the Node viewer's, for the
// files you name. One file at a time, so it needs memory for only one.
//
//   node rust/scripts/compare.mjs docs/guide.mdx [more.mdx ...]
//
// Text, elements, classes, links and anchors must match. Left out on purpose:
// syntax colours, buttons, and the drawings themselves.
import { spawn, spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const repo = fileURLToPath(new URL('../..', import.meta.url));
const binary = process.env.MDXVIEW_BINARY || join(repo, 'rust/target/release/mdxview');
const require = createRequire(join(repo, 'package.json'));
const load = (name) => import(require.resolve(name));

async function fromNode(file) {
  const { createServer } = await import(join(repo, 'node_modules/vite/dist/node/index.js'));
  const { createMdxViewPlugin } = await import(join(repo, 'src/plugin.js'));
  const { resolveTarget } = await import(join(repo, 'src/scanner.js'));
  const target = resolveTarget(file);
  const cacheDir = mkdtempSync(join(tmpdir(), 'mdxview-compare-'));
  const vite = await createServer({
    configFile: false, root: join(repo, 'src/app'), cacheDir, logLevel: 'error', appType: 'custom',
    server: { middlewareMode: true, ws: false, hmr: false, watch: null, fs: { strict: false } },
    optimizeDeps: { noDiscovery: true }, esbuild: { jsx: 'automatic' }, plugins: [createMdxViewPlugin(target)],
  });
  try {
    const { defaultMdxComponents, ViewerContext } = await vite.ssrLoadModule('/components.jsx');
    const doc = await vite.ssrLoadModule(`/@mdxview/doc/${encodeURIComponent(target.initialPath)}.js`);
    const { default: React } = await load('react');
    const { default: Server } = await load('react-dom/server');
    const h = React.createElement;
    // The Node viewer renders only the open tab. Write every panel, as the native one does.
    const Tabs = ({ children }) => {
      const items = React.Children.toArray(children).filter((c) => c.props?.label);
      return h('div', { className: 'sl-tabs' },
        h('div', { className: 'sl-tabs__bar', role: 'tablist' }),
        ...items.map((c, i) => h('div', { key: i, className: 'sl-tabs__panel', role: 'tabpanel' }, c.props.children)));
    };
    const value = { theme: 'light', accent: 'cyan', currentPath: target.initialPath, onNavigate() {}, syncedTabs: {}, localTabs: {}, detailsState: {} };
    const tree = h(ViewerContext.Provider, { value }, h(doc.default, { components: { ...defaultMdxComponents, Tabs } }));
    return { html: Server.renderToStaticMarkup(tree), headings: doc.__mdxviewMeta.headings, error: doc.__mdxviewError };
  } finally {
    await vite.close();
    rmSync(cacheDir, { recursive: true, force: true });
  }
}

async function fromNative(file) {
  const child = spawn(binary, [file, '--no-open', '--port', '4790'], { stdio: ['ignore', 'pipe', 'inherit'] });
  try {
    const url = await new Promise((done, fail) => {
      child.on('error', fail);
      child.on('exit', (code) => fail(new Error(`mdxview stopped with code ${code}`)));
      child.stdout.on('data', (text) => { const found = String(text).match(/http:\S+/); if (found) done(found[0]); });
    });
    const page = await (await fetch(url)).text();
    const html = page.match(/<article class="mv-prose">([\s\S]*)<\/article>/)[1];
    const headings = [...page.matchAll(/<a href="#([^"]*)" class="mv-toc-link mv-toc-d(\d)">([^<]*)</g)].map((m) => ({ id: decode(m[1]), depth: Number(m[2]), text: decode(m[3]) }));
    return { html, headings, error: page.includes('class="mv-error"') };
  } finally {
    child.removeAllListeners('exit');
    child.kill();
  }
}

const decode = (s) => s
  .replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&#x27;|&#39;/g, "'").replace(/&nbsp;/g, '\u00a0').replace(/&amp;/g, '&');

const VOID = new Set(['br', 'hr', 'img', 'input', 'wbr', 'col']);
const COMPARED = ['class', 'href', 'id', 'src', 'alt', 'style', 'start', 'open', 'checked', 'target', 'title'];

/** One line for each element start, element end and run of text. */
function outline(html) {
  const lines = [];
  const stack = [];
  let text = '';
  const flush = () => {
    const clean = decode(text).replace(/\s+/g, ' ').trim();
    if (clean) lines.push(`${'  '.repeat(stack.length)}"${clean}"`);
    text = '';
  };
  let skip = null; // Set inside a part that isn't compared.
  for (const [token, close, name, attrs] of html.matchAll(/<(\/?)([a-zA-Z][\w-]*)((?:[^>"']|"[^"]*"|'[^']*')*)>|[^<]+/g)) {
    if (!name) { if (!skip) text += token; continue; }
    const empty = VOID.has(name) || attrs.trimEnd().endsWith('/');
    if (skip) {
      if (!empty) skip.depth += close ? -1 : 1;
      if (skip.depth === 0) skip = null;
      continue;
    }
    const get = (key) => { const m = attrs.match(new RegExp(`(?:^|\\s)${key}(?:="([^"]*)")?(?=\\s|/|$)`)); return m ? decode(m[1] ?? '') : null; };
    const cls = get('class') ?? '';
    if (!close && /^hljs-/.test(cls)) { stack.push(null); continue; }
    if (close) {
      if (stack.at(-1) === null) { stack.pop(); continue; }
      flush();
      stack.pop();
      continue;
    }
    if (name === 'span' && !attrs) { stack.push(null); continue; } // Wraps coloured code in one viewer only.
    flush();
    if (name === 'button' || cls.startsWith('mv-mermaid-card')) {
      if (name !== 'button') lines.push(`${'  '.repeat(stack.length)}DIAGRAM`);
      skip = { depth: 1 };
      continue;
    }
    const kept = COMPARED.map((key) => [key, get(key)]).filter(([, v]) => v !== null)
      .map(([key, v]) => `${key}=${v.replace(/\s+/g, ' ').trim().replace(/;$/, '')}`);
    lines.push(`${'  '.repeat(stack.length)}<${name}${kept.length ? ` ${kept.join(' ')}` : ''}>`);
    if (!empty) stack.push(name);
  }
  flush();
  return lines;
}

let different = 0;
for (const name of process.argv.slice(2)) {
  const file = resolve(name);
  const [node, native] = [await fromNode(file), await fromNative(file)];
  const toc = (doc) => doc.headings.filter((h) => h.depth >= 2 && h.depth <= 4).map((h) => `${h.depth} #${h.id} ${h.text}`);
  const dir = mkdtempSync(join(tmpdir(), 'mdxview-compare-'));
  writeFileSync(join(dir, 'node'), [...toc(node), ...outline(node.html), ''].join('\n'));
  writeFileSync(join(dir, 'native'), [...toc(native), ...outline(native.html), ''].join('\n'));
  const diff = spawnSync('diff', ['-U2', 'node', 'native'], { cwd: dir, encoding: 'utf8', maxBuffer: 1 << 28 }).stdout;
  rmSync(dir, { recursive: true, force: true });
  const changed = diff.split('\n').filter((l) => /^[-+](?![-+]{2} )/.test(l)).length;
  const drawn = (native.html.match(/class="mv-mmd"/g) || []).length;
  console.log(`${name}: ${changed ? `${changed} lines differ` : 'the same'}; ${outline(native.html).length} lines, ${toc(native).length} headings, ${drawn} diagrams drawn, ${(native.html.match(/class="mv-(problem|diagram-error|error)"/g) || []).length} problems`);
  if (changed) { different = 1; console.log(diff.split('\n').slice(0, Number(process.env.LINES_SHOWN || 60)).join('\n')); }
}
process.exit(different);
