import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';
import { createMdxViewPlugin } from './plugin.js';
import { resolveTarget } from './scanner.js';

const PACKAGE_ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const APP_ROOT = join(PACKAGE_ROOT, 'src', 'app');

export function openInBrowser(url) {
  const platform = process.platform;
  const cmd = platform === 'darwin' ? 'open' : platform === 'win32' ? 'cmd' : 'xdg-open';
  const args = platform === 'win32' ? ['/c', 'start', '', url] : [url];
  try {
    const child = spawn(cmd, args, { stdio: 'ignore', detached: true });
    child.unref();
  } catch {
    // Non-fatal if browser open fails in headless shells
  }
}

/**
 * Create and start an mdxview Vite dev server for a single .mdx/.md file
 * or a directory tree.
 */
export async function createMdxViewServer(options = {}) {
  const {
    target = '.',
    targets = null,
    root = null,
    port = 4173,
    host = '127.0.0.1',
    mdxOnly = false,
    recursive = true,
    logLevel = 'warn',
  } = options;

  const ctx = resolveTarget(targets || target, root, { mdxOnly, recursive });

  // Give each server instance its own Vite cache directory so concurrent
  // mdxview processes never race on a shared node_modules/.vite/deps folder
  // and browsers never mix stale immutable-cached React chunks across restarts.
  const cacheDir = mkdtempSync(join(tmpdir(), 'mdxview-vite-'));
  let cacheCleaned = false;
  const cleanupCacheDir = () => {
    if (cacheCleaned) return;
    cacheCleaned = true;
    try {
      rmSync(cacheDir, { recursive: true, force: true });
    } catch {
      // Best-effort cleanup of temp cache directory
    }
  };
  process.once('exit', cleanupCacheDir);

  let server;
  try {
    server = await createServer({
      configFile: false,
      root: APP_ROOT,
      cacheDir,
      logLevel,
      resolve: {
        dedupe: ['react', 'react-dom', 'react/jsx-runtime', 'react/jsx-dev-runtime'],
      },
      esbuild: {
        jsx: 'automatic',
        jsxImportSource: 'react',
      },
      optimizeDeps: {
        include: [
          'react',
          'react-dom',
          'react-dom/client',
          'react/jsx-runtime',
          'react/jsx-dev-runtime',
          'beautiful-mermaid',
          'mermaid',
          'highlight.js/lib/core',
        ],
      },
      server: {
        host,
        port,
        strictPort: false,
        fs: {
          allow: [PACKAGE_ROOT, ctx.rootDir, cacheDir],
        },
      },
      plugins: [createMdxViewPlugin(ctx)],
    });

    await server.listen();
  } catch (err) {
    process.off('exit', cleanupCacheDir);
    cleanupCacheDir();
    throw err;
  }

  const addr = server.httpServer?.address();
  const actualPort = typeof addr === 'object' && addr ? addr.port : port;
  const displayHost = host === '0.0.0.0' ? 'localhost' : host;
  const query = ctx.initialPath ? `?file=${encodeURIComponent(ctx.initialPath)}` : '';
  const url = `http://${displayHost}:${actualPort}/${query}`;

  return {
    server,
    url,
    baseUrl: `http://${displayHost}:${actualPort}/`,
    port: actualPort,
    host: displayHost,
    mode: ctx.mode,
    target: ctx.absTarget,
    targets: ctx.absTargets,
    rootDir: ctx.rootDir,
    sidebarDir: ctx.sidebarDir,
    initialPath: ctx.initialPath,
    mdxOnly: ctx.mdxOnly,
    recursive: ctx.recursive,
    async close() {
      try {
        await server.close();
      } finally {
        process.off('exit', cleanupCacheDir);
        cleanupCacheDir();
      }
    },
  };
}

/**
 * Convenience entry point for CLI and scripts: starts the server and
 * optionally opens the URL in the system browser.
 */
export async function startMdxView(options = {}) {
  const instance = await createMdxViewServer(options);
  if (options.open !== false) {
    openInBrowser(instance.url);
  }
  return instance;
}

export { resolveTarget, scanDocTree } from './scanner.js';
export { compileDocument, splitFrontmatter } from './compile.js';
