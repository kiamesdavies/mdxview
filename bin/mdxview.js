#!/usr/bin/env node
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { startMdxView } from '../src/index.js';

const pkgPath = join(dirname(fileURLToPath(import.meta.url)), '..', 'package.json');
const pkg = JSON.parse(readFileSync(pkgPath, 'utf8'));

function printHelp() {
  console.log(`
mdxview v${pkg.version}
Zero-config browser preview for local .mdx and .md files and directories.

Usage:
  mdxview [file-or-dir ...] [options]

Options:
  -p, --port <number>   Port to listen on (default: 4173, auto-increments if busy)
  -H, --host <host>     Host to bind to (default: 127.0.0.1)
      --mdx-only        In directory mode, list only .mdx files (hide .md files)
      --shallow         In directory mode, do not recurse into subdirectories
      --root <dir>      Root directory for resolving ../ relative links
      --no-open         Do not automatically open the browser
  -v, --version         Show version
  -h, --help            Show this help

Examples:
  mdxview ./docs/architecture.mdx
  mdxview ./docs/api.mdx ./docs/security.mdx
  mdxview ./docs --mdx-only --shallow
  mdxview . --port 4200 --no-open
`.trim());
}

let parsed;
try {
  parsed = parseArgs({
    allowPositionals: true,
    options: {
      port: { type: 'string', short: 'p', default: '4173' },
      host: { type: 'string', short: 'H', default: '127.0.0.1' },
      root: { type: 'string' },
      'mdx-only': { type: 'boolean', default: false },
      shallow: { type: 'boolean', default: false },
      'no-open': { type: 'boolean', default: false },
      help: { type: 'boolean', short: 'h', default: false },
      version: { type: 'boolean', short: 'v', default: false },
    },
  });
} catch (err) {
  console.error(`Error: ${err.message}\n`);
  printHelp();
  process.exit(1);
}

const { values, positionals } = parsed;

if (values.help) {
  printHelp();
  process.exit(0);
}

if (values.version) {
  console.log(pkg.version);
  process.exit(0);
}

const targets = positionals.length > 0 ? positionals : ['.'];
const port = Number(values.port);
if (!Number.isInteger(port) || port < 1 || port > 65535) {
  console.error(`Error: invalid port "${values.port}"`);
  process.exit(1);
}

try {
  const instance = await startMdxView({
    targets,
    root: values.root || null,
    port,
    host: values.host,
    mdxOnly: values['mdx-only'],
    recursive: !values.shallow,
    open: !values['no-open'],
  });

  const modeLabel =
    instance.mode === 'file'
      ? 'single file'
      : instance.mode === 'files'
        ? `${instance.targets.length} files`
        : [
            'directory tree',
            instance.mdxOnly ? 'mdx-only' : null,
            instance.recursive ? null : 'shallow',
          ].filter(Boolean).join(', ');

  console.log('');
  console.log(`  mdxview v${pkg.version}`);
  console.log(`  URL:    ${instance.url}`);
  console.log(`  Mode:   ${modeLabel}`);
  console.log(`  Target: ${instance.mode === 'files' ? `${instance.targets.length} selected files` : instance.target}`);
  console.log(`  Links:  ${instance.rootDir}`);
  console.log(`  Press Ctrl+C to stop.`);
  console.log('');

  const shutdown = async () => {
    await instance.close();
    process.exit(0);
  };
  process.on('SIGINT', shutdown);
  process.on('SIGTERM', shutdown);
} catch (err) {
  console.error(`mdxview failed: ${err.message}`);
  process.exit(1);
}
