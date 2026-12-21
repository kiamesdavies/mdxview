import React, { Component, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { defaultMdxComponents, FLEXOKI_ACCENTS, ViewerContext } from './components.jsx';

/* ── Error Boundary for Runtime JSX Errors inside MDX ───────────────────── */

class DocErrorBoundary extends Component {
  constructor(props) {
    super(props);
    this.state = { error: null };
  }

  static getDerivedStateFromError(error) {
    return { error };
  }

  componentDidUpdate(prevProps) {
    if (prevProps.resetKey !== this.props.resetKey && this.state.error) {
      this.setState({ error: null });
    }
  }

  render() {
    if (this.state.error) {
      return (
        <div className="mv-error">
          <div className="mv-error-title">Runtime error while rendering MDX</div>
          <div>{this.state.error.message}</div>
          {this.state.error.stack && <pre>{this.state.error.stack}</pre>}
        </div>
      );
    }
    return this.props.children;
  }
}

/* ── File Tree Helpers ──────────────────────────────────────────────────── */

function filterTree(nodes, query) {
  if (!query) return nodes;
  const q = query.toLowerCase();
  const out = [];
  for (const node of nodes) {
    if (node.type === 'file') {
      if (node.name.toLowerCase().includes(q) || node.path.toLowerCase().includes(q)) {
        out.push(node);
      }
    } else if (node.type === 'dir') {
      const children = filterTree(node.children, query);
      if (children.length > 0 || node.name.toLowerCase().includes(q)) {
        out.push({ ...node, children });
      }
    }
  }
  return out;
}

function treeContainsPath(node, targetPath) {
  if (!targetPath || !node) return false;
  if (node.type === 'file') return node.path === targetPath;
  return Array.isArray(node.children) && node.children.some((c) => treeContainsPath(c, targetPath));
}

function countTreeFiles(node) {
  if (!node) return 0;
  if (node.type === 'file') return 1;
  return (node.children || []).reduce((sum, c) => sum + countTreeFiles(c), 0);
}

function TreeNode({ node, activePath, onSelect, forceExpand }) {
  const hasActive = node.type === 'dir' && treeContainsPath(node, activePath);
  const [open, setOpen] = useState(hasActive);

  // Auto-fold inactive segments and auto-expand the active file's ancestor segments
  useEffect(() => {
    if (node.type === 'dir') {
      setOpen(hasActive);
    }
  }, [activePath, hasActive, node.type]);

  const isOpen = forceExpand || open;

  if (node.type === 'file') {
    const active = node.path === activePath;
    return (
      <button
        type="button"
        className={`mv-tree-file ${active ? 'active' : ''}`}
        title={node.path}
        onClick={() => onSelect(node.path)}
      >
        <span className="mv-tree-filename">{node.name}</span>
        <span className="mv-tree-ext">{node.ext}</span>
      </button>
    );
  }

  const fileCount = countTreeFiles(node);

  return (
    <div className="mv-tree-group">
      <button
        type="button"
        className={`mv-tree-dir ${hasActive ? 'has-active' : ''}`}
        onClick={() => setOpen((o) => !o)}
        aria-expanded={isOpen}
      >
        <span className="mv-tree-caret">{isOpen ? '▾' : '▸'}</span>
        <span className="mv-tree-dirname">{node.name}</span>
        <span className="mv-tree-count">{fileCount}</span>
      </button>
      {isOpen && (
        <div className="mv-tree-children">
          {node.children.map((child) => (
            <TreeNode
              key={child.path}
              node={child}
              activePath={activePath}
              onSelect={onSelect}
              forceExpand={forceExpand}
            />
          ))}
        </div>
      )}
    </div>
  );
}

/* ── Frontmatter Summary Strip ──────────────────────────────────────────── */

function formatFmValue(v) {
  if (v === null || v === undefined) return 'null';
  if (typeof v === 'string' || typeof v === 'number' || typeof v === 'boolean') return String(v);
  if (Array.isArray(v)) return v.join(', ');
  if (typeof v === 'object') {
    return Object.entries(v)
      .map(([k, val]) => `${k}: ${val}`)
      .join(' · ');
  }
  return String(v);
}

function FrontmatterDrawer({ frontmatter }) {
  if (!frontmatter || typeof frontmatter !== 'object') return null;
  const entries = Object.entries(frontmatter).filter(([, v]) => v !== undefined);
  if (entries.length === 0) return null;

  return (
    <div className="mv-frontmatter">
      <div className="mv-fm-grid">
        {entries.map(([key, val]) => (
          <div key={key} className="mv-fm-item">
            <span className="mv-fm-key">{key}</span>
            <span className="mv-fm-val">{formatFmValue(val)}</span>
          </div>
        ))}
      </div>
    </div>
  );
}

/* ── Main App ───────────────────────────────────────────────────────────── */

function getInitialTheme() {
  try {
    const saved = localStorage.getItem('mdxview:theme');
    if (saved === 'light' || saved === 'dark') return saved;
  } catch {
    // ignore
  }
  if (window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches) {
    return 'dark';
  }
  return 'light';
}

function getInitialAccent() {
  try {
    const saved = localStorage.getItem('mdxview:accent');
    if (saved && FLEXOKI_ACCENTS[saved]) return saved;
  } catch {
    // ignore
  }
  return 'cyan';
}

function getInitialSyncedTabs() {
  try {
    return JSON.parse(localStorage.getItem('mdxview:tabs') || '{}');
  } catch {
    return {};
  }
}

function getInitialBool(key, fallback) {
  try {
    const saved = localStorage.getItem(key);
    if (saved === 'true') return true;
    if (saved === 'false') return false;
  } catch {
    // ignore
  }
  return fallback;
}

function persistSettingsPatch(patch) {
  try {
    if (typeof patch.theme === 'string') localStorage.setItem('mdxview:theme', patch.theme);
    if (typeof patch.accent === 'string') localStorage.setItem('mdxview:accent', patch.accent);
    if (typeof patch.wide === 'boolean') localStorage.setItem('mdxview:wide', String(patch.wide));
    if (typeof patch.showFrontmatter === 'boolean') localStorage.setItem('mdxview:frontmatter', String(patch.showFrontmatter));
    if (typeof patch.sidebarOpen === 'boolean') localStorage.setItem('mdxview:sidebar', String(patch.sidebarOpen));
    if (patch.syncedTabs && typeof patch.syncedTabs === 'object') {
      localStorage.setItem('mdxview:tabs', JSON.stringify(patch.syncedTabs));
    }
  } catch {
    // ignore
  }
  fetch('/__mdxview/settings', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(patch),
  }).catch(() => {});
}

function getFileFromUrl() {
  const params = new URLSearchParams(window.location.search);
  return params.get('file') || null;
}

function captureReadingAnchor() {
  const scrollY = window.scrollY;
  if (scrollY < 20) {
    return { scrollY: 0, anchor: null };
  }
  const headings = Array.from(
    document.querySelectorAll('.mv-prose h1[id], .mv-prose h2[id], .mv-prose h3[id], .mv-prose h4[id]')
  );
  const vh = window.innerHeight || 800;
  let above = null;
  for (const h of headings) {
    const rectTop = h.getBoundingClientRect().top;
    // Prefer the first heading visibly on screen (below the 52px topbar)
    if (rectTop >= 52 && rectTop <= vh - 80) {
      return { scrollY, anchor: { id: h.id, rectTop } };
    }
    if (rectTop < 52) {
      above = { id: h.id, rectTop };
    } else if (above) {
      break;
    }
  }
  return { scrollY, anchor: above };
}

function restoreReadingAnchor(saved) {
  if (!saved) return;
  if (saved.anchor) {
    const el = document.getElementById(saved.anchor.id);
    if (el) {
      const newDocTop = el.getBoundingClientRect().top + window.scrollY;
      window.scrollTo(0, Math.max(0, newDocTop - saved.anchor.rectTop));
      return;
    }
  }
  window.scrollTo(0, saved.scrollY);
}

export default function App() {
  const [theme, setTheme] = useState(getInitialTheme);
  const [accent, setAccent] = useState(getInitialAccent);
  const [syncedTabs, setSyncedTabs] = useState(getInitialSyncedTabs);
  const [localTabs, setLocalTabs] = useState({});
  const [detailsState, setDetailsState] = useState({});
  const [wide, setWide] = useState(() => getInitialBool('mdxview:wide', false));
  const [manifest, setManifest] = useState(null);
  const [currentPath, setCurrentPath] = useState(getFileFromUrl);
  const [sidebarOpen, setSidebarOpen] = useState(() => getInitialBool('mdxview:sidebar', true));
  const [search, setSearch] = useState('');
  const [showFrontmatter, setShowFrontmatter] = useState(() => getInitialBool('mdxview:frontmatter', false));
  const [showRaw, setShowRaw] = useState(false);
  const [rawText, setRawText] = useState('');

  const [docState, setDocState] = useState({
    loading: true,
    Component: null,
    meta: null,
    error: null,
    rev: 0,
  });

  const [activeHeading, setActiveHeading] = useState('');
  const [pulseLive, setPulseLive] = useState(false);
  const pendingHashRef = useRef(window.location.hash ? window.location.hash.slice(1) : '');
  const pendingScrollAnchorRef = useRef(null);

  // Sync theme & Flexoki accent attributes on <html>
  useEffect(() => {
    document.documentElement.setAttribute('data-theme', theme);
    document.documentElement.setAttribute('data-accent', accent);
    try {
      localStorage.setItem('mdxview:theme', theme);
      localStorage.setItem('mdxview:accent', accent);
    } catch {
      // ignore
    }
  }, [theme, accent]);

  // Load manifest and hydrate persisted cross-port settings (~/.config/mdxview/settings.json)
  const loadManifest = useCallback(async () => {
    const res = await fetch('/__mdxview/manifest', { cache: 'no-store' });
    if (!res.ok) throw new Error(`Failed to load manifest (${res.status})`);
    const data = await res.json();
    setManifest(data);
    const saved = data.settings || {};
    if (saved.theme === 'light' || saved.theme === 'dark') {
      setTheme(saved.theme);
    }
    if (typeof saved.accent === 'string' && FLEXOKI_ACCENTS[saved.accent]) {
      setAccent(saved.accent);
    }
    if (typeof saved.wide === 'boolean') {
      setWide(saved.wide);
      try { localStorage.setItem('mdxview:wide', String(saved.wide)); } catch { /* ignore */ }
    }
    if (typeof saved.showFrontmatter === 'boolean') {
      setShowFrontmatter(saved.showFrontmatter);
      try { localStorage.setItem('mdxview:frontmatter', String(saved.showFrontmatter)); } catch { /* ignore */ }
    }
    if (saved.syncedTabs && typeof saved.syncedTabs === 'object') {
      setSyncedTabs(saved.syncedTabs);
      try { localStorage.setItem('mdxview:tabs', JSON.stringify(saved.syncedTabs)); } catch { /* ignore */ }
    }
    setSidebarOpen((prev) => {
      if (data.mode === 'file') return false;
      return typeof saved.sidebarOpen === 'boolean' ? saved.sidebarOpen : prev;
    });
    setCurrentPath((cur) => cur || data.initialPath || null);
  }, []);

  useEffect(() => {
    loadManifest().catch((err) => {
      setDocState({ loading: false, Component: null, meta: null, error: { message: err.message }, rev: 0 });
    });
  }, [loadManifest]);

  // Browser Back/Forward support
  useEffect(() => {
    const onPop = () => {
      const next = getFileFromUrl();
      if (next) {
        pendingHashRef.current = window.location.hash ? window.location.hash.slice(1) : '';
        setCurrentPath(next);
      }
    };
    window.addEventListener('popstate', onPop);
    return () => window.removeEventListener('popstate', onPop);
  }, []);

  // Load compiled MDX/MD virtual module
  const loadDoc = useCallback(async (relPath, rev = Date.now(), preserveScroll = false) => {
    if (!relPath) return;
    if (preserveScroll && !pendingScrollAnchorRef.current) {
      pendingScrollAnchorRef.current = captureReadingAnchor();
    } else if (!preserveScroll) {
      pendingScrollAnchorRef.current = null;
      setDocState((s) => ({ ...s, loading: true }));
    }

    try {
      const modUrl = `/@mdxview/doc/${encodeURIComponent(relPath)}.js?t=${rev}`;
      const mod = await import(/* @vite-ignore */ modUrl);
      const meta = mod.__mdxviewMeta || null;
      const err = mod.__mdxviewError || null;

      if (meta?.title) {
        document.title = `${meta.title} · mdxview`;
      }

      setDocState({
        loading: false,
        Component: err ? null : () => mod.default,
        meta,
        error: err,
        rev,
      });

      if (!preserveScroll && pendingHashRef.current) {
        const hashId = decodeURIComponent(pendingHashRef.current);
        pendingHashRef.current = '';
        requestAnimationFrame(() => {
          const el = document.getElementById(hashId);
          if (el) {
            const top = el.getBoundingClientRect().top + window.scrollY - 68;
            window.scrollTo({ top: Math.max(0, top), behavior: 'auto' });
          }
        });
      } else if (!preserveScroll) {
        window.scrollTo(0, 0);
      }
    } catch (err) {
      pendingScrollAnchorRef.current = null;
      setDocState({
        loading: false,
        Component: null,
        meta: null,
        error: { message: err?.message || String(err), relPath },
        rev,
      });
    }
  }, []);

  // Restore heading-anchored scroll position synchronously after React commits an HMR reload
  useLayoutEffect(() => {
    if (!pendingScrollAnchorRef.current || docState.loading) return;
    const saved = pendingScrollAnchorRef.current;
    pendingScrollAnchorRef.current = null;
    restoreReadingAnchor(saved);
  }, [docState.rev, docState.loading]);

  useEffect(() => {
    if (currentPath) {
      loadDoc(currentPath, Date.now(), false);
    }
  }, [currentPath, loadDoc]);

  // Load raw text when source toggle is active
  useEffect(() => {
    if (!showRaw || !currentPath) return;
    fetch(`/__mdxview/raw?path=${encodeURIComponent(currentPath)}`, { cache: 'no-store' })
      .then((r) => r.text())
      .then(setRawText)
      .catch(() => setRawText(''));
  }, [showRaw, currentPath, docState.rev]);

  // Live reload over Vite HMR WebSocket
  useEffect(() => {
    if (!import.meta.hot) return;
    const handler = (payload) => {
      setPulseLive(true);
      setTimeout(() => setPulseLive(false), 950);

      if (payload?.event === 'add' || payload?.event === 'unlink') {
        loadManifest().catch(() => {});
      }
      if (payload?.path && payload.path === currentPath) {
        loadDoc(currentPath, Date.now(), true);
      }
    };
    import.meta.hot.on('mdxview:update', handler);
    return () => {
      import.meta.hot.off('mdxview:update', handler);
    };
  }, [currentPath, loadDoc, loadManifest]);

  // Active-heading scroll spy for TOC
  const tocHeadings = useMemo(
    () => (docState.meta?.headings || []).filter((h) => h.depth >= 2 && h.depth <= 4 && h.id),
    [docState.meta]
  );

  useEffect(() => {
    if (tocHeadings.length === 0 || showRaw) return;
    const elements = tocHeadings.map((h) => document.getElementById(h.id)).filter(Boolean);
    if (elements.length === 0) return;

    const observer = new IntersectionObserver(
      (entries) => {
        const visible = entries
          .filter((e) => e.isIntersecting)
          .sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top);
        if (visible.length > 0) {
          setActiveHeading(visible[0].target.id);
        }
      },
      { rootMargin: '-56px 0px -72% 0px', threshold: 0 }
    );

    for (const el of elements) observer.observe(el);
    return () => observer.disconnect();
  }, [tocHeadings, docState.rev, showRaw]);

  const navigateTo = useCallback((relPath, hash = '') => {
    pendingHashRef.current = hash;
    setShowRaw(false);
    const nextUrl = `?file=${encodeURIComponent(relPath)}${hash ? `#${hash}` : ''}`;
    window.history.pushState(null, '', nextUrl);
    setCurrentPath(relPath);
  }, []);

  const setSyncedTab = useCallback((key, value) => {
    setSyncedTabs((prev) => {
      const next = { ...prev, [key]: value };
      persistSettingsPatch({ syncedTabs: next });
      return next;
    });
  }, []);

  const toggleWide = useCallback(() => {
    setWide((v) => {
      const next = !v;
      persistSettingsPatch({ wide: next });
      return next;
    });
  }, []);

  const toggleTheme = useCallback(() => {
    setTheme((t) => {
      const next = t === 'dark' ? 'light' : 'dark';
      persistSettingsPatch({ theme: next });
      return next;
    });
  }, []);

  const selectAccent = useCallback((key) => {
    setAccent(key);
    persistSettingsPatch({ accent: key });
  }, []);

  const toggleFrontmatter = useCallback(() => {
    setShowFrontmatter((v) => {
      const next = !v;
      persistSettingsPatch({ showFrontmatter: next });
      return next;
    });
  }, []);

  const toggleSidebar = useCallback(() => {
    setSidebarOpen((v) => {
      const next = !v;
      if (manifest?.mode !== 'file') {
        persistSettingsPatch({ sidebarOpen: next });
      }
      return next;
    });
  }, [manifest?.mode]);

  const setLocalTab = useCallback((key, value) => {
    setLocalTabs((prev) => (prev[key] === value ? prev : { ...prev, [key]: value }));
  }, []);

  const setDetailsOpen = useCallback((key, isOpen) => {
    setDetailsState((prev) => (prev[key] === isOpen ? prev : { ...prev, [key]: isOpen }));
  }, []);

  const filteredTree = useMemo(
    () => filterTree(manifest?.tree || [], search.trim()),
    [manifest, search]
  );

  const hasToc = tocHeadings.length > 0 && !showRaw;
  const layoutClass = [
    'mv-layout',
    !sidebarOpen ? 'no-sidebar' : '',
    !hasToc ? 'no-toc' : '',
  ]
    .filter(Boolean)
    .join(' ');

  const DocComponent = docState.Component ? docState.Component() : null;
  const hasFrontmatter = Boolean(docState.meta?.frontmatter && Object.keys(docState.meta.frontmatter).length > 0);

  return (
    <ViewerContext.Provider value={{
      theme,
      accent,
      currentPath: currentPath || '',
      onNavigate: navigateTo,
      syncedTabs,
      setSyncedTab,
      localTabs,
      setLocalTab,
      detailsState,
      setDetailsOpen,
    }}>
      <div className="mv-shell">
        <header className="mv-topbar">
          <div className="mv-topbar-left">
            <button
              type="button"
              className={`mv-btn ${sidebarOpen ? 'active' : ''}`}
              onClick={toggleSidebar}
              title="Toggle file sidebar"
            >
              Files
            </button>
            <span className="mv-brand">
              <span className={`mv-live-dot ${pulseLive ? 'pulse' : ''}`} title="Live reload active" />
              mdxview
            </span>
            {currentPath && <span className="mv-breadcrumb" title={currentPath}>{currentPath}</span>}
            {docState.meta?.format && (
              <span className="mv-format-pill">{docState.meta.format}</span>
            )}
          </div>

          <div className="mv-topbar-right">
            <div className="mv-accents" title="Flexoki accent colour">
              {['cyan', 'purple', 'blue', 'orange', 'green'].map((key) => {
                const info = FLEXOKI_ACCENTS[key];
                return (
                  <button
                    key={key}
                    type="button"
                    aria-label={`Flexoki ${info.label} accent`}
                    title={`Flexoki ${info.label}`}
                    className={`mv-swatch ${accent === key ? 'active' : ''}`}
                    style={{ background: info[theme] }}
                    onClick={() => selectAccent(key)}
                  />
                );
              })}
            </div>
            {hasFrontmatter && (
              <button
                type="button"
                className={`mv-btn ${showFrontmatter ? 'active' : ''}`}
                onClick={toggleFrontmatter}
              >
                Metadata
              </button>
            )}
            <button
              type="button"
              className={`mv-btn ${showRaw ? 'active' : ''}`}
              onClick={() => setShowRaw((v) => !v)}
            >
              {showRaw ? 'Rendered' : 'Source'}
            </button>
            <button
              type="button"
              className={`mv-btn ${wide ? 'active' : ''}`}
              onClick={toggleWide}
              title="Toggle wide reading layout"
            >
              {wide ? 'Standard' : 'Wide'}
            </button>
            <button
              type="button"
              className="mv-btn"
              onClick={toggleTheme}
            >
              {theme === 'dark' ? 'Light' : 'Dark'}
            </button>
          </div>
        </header>

        <div className={layoutClass}>
          {sidebarOpen && (
            <aside className="mv-sidebar">
              <input
                type="search"
                className="mv-search"
                placeholder="Filter files..."
                value={search}
                onChange={(e) => setSearch(e.target.value)}
              />
              {filteredTree.length === 0 ? (
                <div style={{ fontSize: '0.82rem', color: 'var(--ink-muted)', padding: '8px' }}>
                  No matching files.
                </div>
              ) : (
                filteredTree.map((node) => (
                  <TreeNode
                    key={node.path}
                    node={node}
                    activePath={currentPath}
                    onSelect={(p) => navigateTo(p)}
                    forceExpand={Boolean(search.trim())}
                  />
                ))
              )}
            </aside>
          )}

          <main className="mv-main">
            <div className={`mv-article-wrap ${wide ? 'wide' : ''}`}>
              {showFrontmatter && <FrontmatterDrawer frontmatter={docState.meta?.frontmatter} />}

              {docState.error && (
                <div className="mv-error">
                  <div className="mv-error-title">
                    Compile error in {docState.error.relPath || currentPath}
                    {docState.error.line ? ` (line ${docState.error.line}${docState.error.column ? `, col ${docState.error.column}` : ''})` : ''}
                  </div>
                  <div>{docState.error.message}</div>
                  {docState.error.snippet && <pre>{docState.error.snippet}</pre>}
                </div>
              )}

              {showRaw ? (
                <pre className="mv-raw-view"><code>{rawText}</code></pre>
              ) : docState.loading && !DocComponent ? (
                <div style={{ color: 'var(--ink-muted)', padding: '32px 0' }}>Loading document...</div>
              ) : DocComponent ? (
                <article className="mv-prose">
                  <DocErrorBoundary resetKey={`${currentPath}:${docState.rev}`}>
                    <DocComponent components={defaultMdxComponents} />
                  </DocErrorBoundary>
                </article>
              ) : !docState.error ? (
                <div style={{ color: 'var(--ink-muted)', padding: '32px 0' }}>
                  Select a Markdown or MDX file from the sidebar to view it.
                </div>
              ) : null}
            </div>
          </main>

          {hasToc && (
            <nav className="mv-toc" aria-label="On this page">
              <div className="mv-toc-title">On this page</div>
              <ul className="mv-toc-list">
                {tocHeadings.map((h) => (
                  <li key={`${h.depth}-${h.id}`}>
                    <a
                      href={`#${h.id}`}
                      className={`mv-toc-link mv-toc-d${h.depth} ${activeHeading === h.id ? 'active' : ''}`}
                      onClick={(e) => {
                        e.preventDefault();
                        const el = document.getElementById(h.id);
                        if (el) {
                          const top = el.getBoundingClientRect().top + window.scrollY - 68;
                          window.scrollTo({ top: Math.max(0, top), behavior: 'smooth' });
                        }
                        setActiveHeading(h.id);
                        window.history.replaceState(null, '', `${window.location.pathname}${window.location.search}#${h.id}`);
                      }}
                    >
                      {h.text}
                    </a>
                  </li>
                ))}
              </ul>
            </nav>
          )}
        </div>
      </div>
    </ViewerContext.Provider>
  );
}
