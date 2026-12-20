import { execFile } from 'node:child_process';
import { existsSync, readFileSync, statSync, watch as fsWatch } from 'node:fs';
import { basename, dirname, extname, relative } from 'node:path';
import { compileDocument } from './compile.js';
import { findFirstDoc, isDocFile, resolveSafePath, scanDocTree, toPosixPath } from './scanner.js';

const VIRTUAL_PREFIX = '/@mdxview/doc/';
const RESOLVED_PREFIX = '\0mdxview:doc:';

const MIME_TYPES = {
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.gif': 'image/gif',
  '.svg': 'image/svg+xml',
  '.webp': 'image/webp',
  '.ico': 'image/x-icon',
  '.pdf': 'application/pdf',
  '.json': 'application/json; charset=utf-8',
  '.txt': 'text/plain; charset=utf-8',
};

export function createMdxViewPlugin(ctx) {
  let viteServer = null;
  const watchedPaths = new Set();
  const watchedFiles = new Set();
  const dirWatchers = new Map();
  const pendingUpdates = new Map();

  function emitDocUpdate(eventName, absFile, rel) {
    if (!viteServer) return;
    if (pendingUpdates.has(rel)) {
      clearTimeout(pendingUpdates.get(rel));
    }
    const timer = setTimeout(() => {
      pendingUpdates.delete(rel);
      const exists = existsSync(absFile);
      // Treat unlink followed by immediate recreate (macOS/editor atomic save) as a normal change
      const resolvedEvent = eventName === 'unlink' && exists ? 'change' : eventName;

      for (const [id, mod] of viteServer.moduleGraph.idToModuleMap.entries()) {
        if (id.startsWith(RESOLVED_PREFIX)) {
          const modRel = decodeModuleRelPath(id);
          if (modRel === rel) {
            viteServer.moduleGraph.invalidateModule(mod);
          }
        }
      }

      viteServer.ws.send({
        type: 'custom',
        event: 'mdxview:update',
        data: { event: resolvedEvent, path: rel },
      });
    }, 60);
    pendingUpdates.set(rel, timer);
  }

  /**
   * Watch a single file safely across atomic saves (write-temp + rename), which
   * replace the file inode on macOS and can drop direct file watches.
   */
  function watchFileInodeSafe(absFile) {
    if (watchedFiles.has(absFile)) return;
    watchedFiles.add(absFile);

    const parentDir = dirname(absFile);
    if (!dirWatchers.has(parentDir)) {
      const targetNames = new Map();
      try {
        const watcher = fsWatch(parentDir, { persistent: false }, (_ev, fname) => {
          if (!fname) return;
          const name = String(fname);
          const trackedAbs = targetNames.get(name);
          if (!trackedAbs) return;
          const rel = toPosixPath(relative(ctx.rootDir, trackedAbs));
          if (rel.startsWith('..')) return;
          emitDocUpdate(existsSync(trackedAbs) ? 'change' : 'unlink', trackedAbs, rel);
        });
        watcher.on('error', () => {});
        dirWatchers.set(parentDir, { watcher, targetNames });
      } catch {
        // Fall back to chokidar if fs.watch fails on an exotic filesystem
        if (viteServer && !watchedPaths.has(absFile)) {
          viteServer.watcher.add(absFile);
          watchedPaths.add(absFile);
        }
        return;
      }
    }
    dirWatchers.get(parentDir).targetNames.set(basename(absFile), absFile);
  }

  function buildManifest() {
    const tree =
      ctx.mode === 'file' || ctx.mode === 'files'
        ? (ctx.fileEntries || [])
        : scanDocTree(ctx.sidebarDir, ctx.rootDir, {
            mdxOnly: ctx.mdxOnly,
            maxDepth: ctx.recursive === false ? 0 : 6,
          });
    const initialPath = ctx.initialPath || findFirstDoc(tree);
    return {
      mode: ctx.mode,
      rootDir: ctx.rootDir,
      sidebarDir: ctx.sidebarDir,
      sidebarRel: toPosixPath(relative(ctx.rootDir, ctx.sidebarDir)) || '.',
      initialPath,
      tree,
    };
  }

  function decodeModuleRelPath(id) {
    // Strip prefix and trailing .js (added so Vite treats it as JS module) + query string
    const withoutQuery = id.split('?')[0];
    const encoded = withoutQuery.slice(RESOLVED_PREFIX.length).replace(/\.js$/, '');
    return decodeURIComponent(encoded);
  }

  return {
    name: 'mdxview-plugin',
    enforce: 'pre',

    configureServer(server) {
      viteServer = server;

      if (ctx.mode === 'file' || ctx.mode === 'files') {
        // Inode-safe non-recursive parent dir watches filtered strictly to target file(s)
        const targets = Array.isArray(ctx.absTargets) && ctx.absTargets.length > 0
          ? ctx.absTargets
          : [ctx.absTarget];
        for (const p of targets) {
          watchFileInodeSafe(p);
        }
      } else {
        // Directory mode: chokidar watches the target directory tree cleanly
        server.watcher.add(ctx.sidebarDir);
        watchedPaths.add(ctx.sidebarDir);
      }

      server.httpServer?.once('close', () => {
        for (const timer of pendingUpdates.values()) clearTimeout(timer);
        pendingUpdates.clear();
        for (const { watcher } of dirWatchers.values()) {
          try { watcher.close(); } catch { /* ignore */ }
        }
        dirWatchers.clear();
      });

      const handleFsEvent = (eventName) => (filePath) => {
        if (!isDocFile(filePath)) return;
        const rel = toPosixPath(relative(ctx.rootDir, filePath));
        if (rel.startsWith('..')) return;
        emitDocUpdate(eventName, filePath, rel);
      };

      server.watcher.on('change', handleFsEvent('change'));
      server.watcher.on('add', handleFsEvent('add'));
      server.watcher.on('unlink', handleFsEvent('unlink'));

      server.middlewares.use((req, res, next) => {
        const url = new URL(req.url || '/', 'http://localhost');

        if (url.pathname === '/__mdxview/manifest') {
          try {
            const manifest = buildManifest();
            res.setHeader('Content-Type', 'application/json; charset=utf-8');
            res.setHeader('Cache-Control', 'no-store');
            res.end(JSON.stringify(manifest));
          } catch (err) {
            res.statusCode = 500;
            res.end(JSON.stringify({ error: err.message }));
          }
          return;
        }

        if (url.pathname === '/__mdxview/raw') {
          const reqPath = url.searchParams.get('path');
          if (!reqPath) {
            res.statusCode = 400;
            res.end('Missing path parameter');
            return;
          }
          try {
            const { abs } = resolveSafePath(ctx.rootDir, reqPath);
            if (!existsSync(abs) || !statSync(abs).isFile()) {
              res.statusCode = 404;
              res.end('File not found');
              return;
            }
            res.setHeader('Content-Type', 'text/plain; charset=utf-8');
            res.setHeader('Cache-Control', 'no-store');
            res.end(readFileSync(abs, 'utf8'));
          } catch (err) {
            res.statusCode = 403;
            res.end(err.message);
          }
          return;
        }

        if (url.pathname === '/__mdxview/d2' && req.method === 'POST') {
          let body = '';
          req.on('data', (chunk) => { body += chunk; });
          req.on('end', () => {
            try {
              const { code = '', theme = 'light', sketch = false } = JSON.parse(body || '{}');
              const args = [
                `--theme=${theme === 'dark' ? '200' : '1'}`,
                '--pad=24',
                ...(sketch ? ['--sketch'] : []),
                '-',
                '-',
              ];
              const child = execFile('d2', args, { maxBuffer: 8 * 1024 * 1024 }, (err, stdout, stderr) => {
                if (err) {
                  res.statusCode = 500;
                  res.end(stderr || err.message || 'd2 CLI failed (is d2 installed?)');
                  return;
                }
                res.setHeader('Content-Type', 'image/svg+xml; charset=utf-8');
                res.setHeader('Cache-Control', 'no-store');
                res.end(stdout);
              });
              child.stdin.end(code);
            } catch (err) {
              res.statusCode = 400;
              res.end(err.message);
            }
          });
          return;
        }

        if (url.pathname === '/__mdxview/asset') {
          const reqPath = url.searchParams.get('path');
          if (!reqPath) {
            res.statusCode = 400;
            res.end('Missing path parameter');
            return;
          }
          try {
            const { abs } = resolveSafePath(ctx.rootDir, reqPath);
            if (!existsSync(abs) || !statSync(abs).isFile()) {
              res.statusCode = 404;
              res.end('Asset not found');
              return;
            }
            const mime = MIME_TYPES[extname(abs).toLowerCase()] || 'application/octet-stream';
            res.setHeader('Content-Type', mime);
            res.setHeader('Cache-Control', 'no-store');
            res.end(readFileSync(abs));
          } catch (err) {
            res.statusCode = 403;
            res.end(err.message);
          }
          return;
        }

        next();
      });
    },

    resolveId(id) {
      if (id.startsWith(VIRTUAL_PREFIX)) {
        const rest = id.slice(VIRTUAL_PREFIX.length);
        return RESOLVED_PREFIX + rest;
      }
      return null;
    },

    async load(id) {
      if (!id.startsWith(RESOLVED_PREFIX)) return null;
      const relPath = decodeModuleRelPath(id);
      const { abs, rel } = resolveSafePath(ctx.rootDir, relPath);
      if (!existsSync(abs) || !statSync(abs).isFile()) {
        return `export default function MissingDoc() { return null; }\nexport const __mdxviewMeta = ${JSON.stringify({
          title: rel,
          relPath: rel,
          format: 'md',
          frontmatter: null,
          headings: [],
          byteLength: 0,
          lineCount: 0,
        })};\nexport const __mdxviewError = ${JSON.stringify({
          message: `File not found: ${rel}`,
          relPath: rel,
          line: null,
          column: null,
          snippet: '',
        })};\n`;
      }

      const insideWatchedDir =
        ctx.mode === 'dir' &&
        !toPosixPath(relative(ctx.sidebarDir, abs)).startsWith('..');
      if (viteServer && !insideWatchedDir && !watchedPaths.has(abs)) {
        watchFileInodeSafe(abs);
      }

      return compileDocument(abs, rel);
    },
  };
}
