import { existsSync, readdirSync, statSync } from 'node:fs';
import { basename, dirname, extname, isAbsolute, join, relative, resolve, sep } from 'node:path';

export const DOC_EXTENSIONS = new Set(['.mdx', '.md', '.markdown']);

export const DEFAULT_IGNORE = new Set([
  'node_modules',
  '.git',
  'target',
  'dist',
  'build',
  'out',
  '.next',
  '.nuxt',
  '.astro',
  '.cache',
  '.turbo',
  '.venv',
  '__pycache__',
  'coverage',
  '.DS_Store',
]);

export function toPosixPath(p) {
  return p.split(sep).join('/');
}

export function isDocFile(filePath, mdxOnly = false) {
  const ext = extname(filePath).toLowerCase();
  return mdxOnly ? ext === '.mdx' : DOC_EXTENSIONS.has(ext);
}

/**
 * Find the nearest enclosing .git directory up to maxDepth parents,
 * so single-file previews can still resolve sibling/parent relative links
 * inside the same repository safely.
 */
export function findGitRoot(startDir, maxDepth = 4) {
  let current = resolve(startDir);
  for (let i = 0; i <= maxDepth; i++) {
    if (existsSync(join(current, '.git'))) {
      return current;
    }
    const parent = dirname(current);
    if (parent === current) break;
    current = parent;
  }
  return null;
}

function commonParentDir(paths) {
  const splitPaths = paths.map((p) => resolve(p).split(sep));
  const first = splitPaths[0];
  let len = first.length;
  for (const parts of splitPaths.slice(1)) {
    let i = 0;
    while (i < len && i < parts.length && parts[i] === first[i]) i++;
    len = i;
  }
  const joined = first.slice(0, len).join(sep);
  return joined || sep;
}

/**
 * Resolve one or more target files or a target directory passed via CLI or library options.
 */
export function resolveTarget(targetInput = '.', explicitRoot = null, opts = {}) {
  const mdxOnly = Boolean(opts.mdxOnly);
  const recursive = opts.recursive !== false;
  const inputs = Array.isArray(targetInput)
    ? (targetInput.length > 0 ? targetInput : ['.'])
    : [targetInput || '.'];

  const absList = inputs.map((t) => {
    const abs = resolve(t);
    if (!existsSync(abs)) {
      throw new Error(`Target does not exist: ${abs}`);
    }
    return { abs, stat: statSync(abs) };
  });

  if (absList.length === 1 && absList[0].stat.isDirectory()) {
    const absTarget = absList[0].abs;
    const rootDir = explicitRoot
      ? resolve(explicitRoot)
      : (findGitRoot(absTarget) || absTarget);
    return {
      mode: 'dir',
      absTarget,
      absTargets: [absTarget],
      rootDir,
      sidebarDir: absTarget,
      fileEntries: null,
      initialPath: null,
      mdxOnly,
      recursive,
    };
  }

  for (const item of absList) {
    if (!item.stat.isFile()) {
      throw new Error(`When passing multiple targets, all targets must be files (got directory: ${item.abs})`);
    }
  }

  const dirs = absList.map((x) => dirname(x.abs));
  const baseDir = dirs.length === 1 ? dirs[0] : commonParentDir(dirs);
  const rootDir = explicitRoot
    ? resolve(explicitRoot)
    : (findGitRoot(baseDir) || baseDir);

  const fileEntries = absList.map(({ abs }) => {
    const rel = toPosixPath(relative(rootDir, abs));
    if (rel.startsWith('..') || isAbsolute(rel)) {
      throw new Error(`Target file ${abs} is outside root ${rootDir}`);
    }
    const ext = extname(abs).toLowerCase();
    return {
      type: 'file',
      name: basename(abs),
      ext: ext.slice(1) || 'md',
      path: rel,
    };
  });

  return {
    mode: fileEntries.length === 1 ? 'file' : 'files',
    absTarget: absList[0].abs,
    absTargets: absList.map((x) => x.abs),
    rootDir,
    sidebarDir: baseDir,
    fileEntries,
    initialPath: fileEntries[0].path,
    mdxOnly,
    recursive,
  };
}

/**
 * Safely resolve a relative POSIX path inside rootDir, blocking traversal.
 */
export function resolveSafePath(rootDir, relPosixPath) {
  const cleaned = decodeURIComponent(String(relPosixPath || '')).replace(/^\/+/, '');
  const abs = resolve(rootDir, cleaned);
  const rel = relative(rootDir, abs);
  if (rel.startsWith('..') || isAbsolute(rel)) {
    throw new Error(`Path escapes root directory: ${relPosixPath}`);
  }
  return { abs, rel: toPosixPath(rel) };
}

/**
 * Scan a directory recursively for .mdx and .md files into a sorted tree.
 */
export function scanDocTree(dir, rootDir, opts = {}) {
  const ignore = opts.ignore || DEFAULT_IGNORE;
  const maxDepth = opts.maxDepth ?? 6;
  const maxFiles = opts.maxFiles ?? 2000;
  const mdxOnly = Boolean(opts.mdxOnly);
  const state = { count: 0 };

  function walk(currentDir, depth) {
    if (depth > maxDepth || state.count >= maxFiles) return [];
    let entries;
    try {
      entries = readdirSync(currentDir, { withFileTypes: true });
    } catch {
      return [];
    }

    const dirs = [];
    const files = [];

    for (const entry of entries) {
      if (entry.name.startsWith('.') && entry.name !== '.agents') continue;
      if (ignore.has(entry.name)) continue;

      const abs = join(currentDir, entry.name);
      if (entry.isDirectory()) {
        if (depth >= maxDepth) continue;
        const children = walk(abs, depth + 1);
        if (children.length > 0) {
          dirs.push({
            type: 'dir',
            name: entry.name,
            path: toPosixPath(relative(rootDir, abs)),
            children,
          });
        }
      } else if (entry.isFile() && isDocFile(entry.name, mdxOnly)) {
        state.count++;
        const ext = extname(entry.name).toLowerCase();
        files.push({
          type: 'file',
          name: entry.name,
          ext: ext.slice(1),
          path: toPosixPath(relative(rootDir, abs)),
        });
      }
    }

    dirs.sort((a, b) => a.name.localeCompare(b.name));
    files.sort((a, b) => {
      // Float README files first, then MDX before MD on same basename
      const aReadme = a.name.toLowerCase().startsWith('readme.');
      const bReadme = b.name.toLowerCase().startsWith('readme.');
      if (aReadme !== bReadme) return aReadme ? -1 : 1;
      return a.name.localeCompare(b.name);
    });

    return [...dirs, ...files];
  }

  return walk(dir, 0);
}

export function findFirstDoc(tree) {
  for (const node of tree) {
    if (node.type === 'file') return node.path;
    if (node.type === 'dir') {
      const found = findFirstDoc(node.children);
      if (found) return found;
    }
  }
  return null;
}
