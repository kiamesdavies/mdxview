import React, { createContext, useContext, useEffect, useId, useMemo, useRef, useState } from 'react';
import { renderMermaidSVG } from 'beautiful-mermaid';
import mermaid from 'mermaid';
import hljs from 'highlight.js/lib/common';

export const FLEXOKI_ACCENTS = {
  cyan:    { label: 'Cyan',    light: '#24837B', dark: '#3AA99F' },
  purple:  { label: 'Purple',  light: '#5E409D', dark: '#8B7EC8' },
  blue:    { label: 'Blue',    light: '#205EA6', dark: '#4385BE' },
  orange:  { label: 'Orange',  light: '#BC5215', dark: '#DA702C' },
  green:   { label: 'Green',   light: '#66800B', dark: '#879A39' },
};

export const ViewerContext = createContext({
  theme: 'light',
  accent: 'cyan',
  currentPath: '',
  onNavigate: () => {},
  syncedTabs: {},
  setSyncedTab: () => {},
  localTabs: {},
  setLocalTab: () => {},
  detailsState: {},
  setDetailsOpen: () => {},
});

/* ── Minimal Crisp SVG Icons (Zero External Dependencies) ────────────────── */

function AsideIcon({ type }) {
  const props = { className: 'sl-aside__icon', viewBox: '0 0 24 24', fill: 'none', stroke: 'currentColor', strokeWidth: 2, strokeLinecap: 'round', strokeLinejoin: 'round' };
  if (type === 'tip') {
    return <svg {...props}><path d="M12 2l2.4 7.2L22 12l-7.6 2.8L12 22l-2.4-7.2L2 12l7.6-2.8z" /></svg>;
  }
  if (type === 'caution') {
    return <svg {...props}><path d="M10.3 3.9L1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z" /><line x1="12" y1="9" x2="12" y2="13" /><line x1="12" y1="17" x2="12.01" y2="17" /></svg>;
  }
  if (type === 'danger') {
    return <svg {...props}><polygon points="7.86 2 16.14 2 22 7.86 22 16.14 16.14 22 7.86 22 2 16.14 2 7.86 7.86 2" /><line x1="12" y1="8" x2="12" y2="12" /><line x1="12" y1="16" x2="12.01" y2="16" /></svg>;
  }
  return <svg {...props}><circle cx="12" cy="12" r="10" /><line x1="12" y1="16" x2="12" y2="12" /><line x1="12" y1="8" x2="12.01" y2="8" /></svg>;
}

const CARD_ICONS = {
  layers: <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2"><polygon points="12 2 2 7 12 12 22 7 12 2" /><polyline points="2 17 12 22 22 17" /><polyline points="2 12 12 17 22 12" /></svg>,
  shield: <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" /></svg>,
  terminal: <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2"><polyline points="4 17 10 11 4 5" /><line x1="12" y1="19" x2="20" y2="19" /></svg>,
  book: <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20" /><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z" /></svg>,
  check: <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2"><polyline points="20 6 9 17 4 12" /></svg>,
  rocket: <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2"><path d="M4.5 16.5c-1.5 1.26-2 5-2 5s3.74-.5 5-2c.71-.84.7-2.13-.09-2.91a2.18 2.18 0 0 0-2.91-.09z" /><path d="M12 15l-3-3a22 22 0 0 1 2-3.95A12.88 12.88 0 0 1 22 2c0 2.72-.78 7.5-6 11a22.35 22.35 0 0 1-4 2z" /></svg>,
  setting: <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2"><circle cx="12" cy="12" r="3" /><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" /></svg>,
  server: <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2"><rect x="2" y="2" width="20" height="8" rx="2" /><rect x="2" y="14" width="20" height="8" rx="2" /><line x1="6" y1="6" x2="6.01" y2="6" /><line x1="6" y1="18" x2="6.01" y2="18" /></svg>,
};

/* ── Navigation Helper ──────────────────────────────────────────────────── */

function resolveRelPosix(currentFilePath, targetHref) {
  const parts = currentFilePath.split('/');
  parts.pop();
  for (const seg of targetHref.split('/')) {
    if (!seg || seg === '.') continue;
    if (seg === '..') {
      if (parts.length > 0) parts.pop();
    } else {
      parts.push(seg);
    }
  }
  return parts.join('/');
}

function useSmartLink(href) {
  const { currentPath, onNavigate } = useContext(ViewerContext);
  if (!href) return { resolvedHref: '', isExternal: false, onClick: undefined };

  if (/^(https?:|mailto:|tel:)/i.test(href)) {
    return { resolvedHref: href, isExternal: true, onClick: undefined };
  }

  if (href.startsWith('#')) {
    return {
      resolvedHref: href,
      isExternal: false,
      onClick: (e) => {
        e.preventDefault();
        const id = decodeURIComponent(href.slice(1));
        const el = document.getElementById(id);
        if (el) {
          const top = el.getBoundingClientRect().top + window.scrollY - 68;
          window.scrollTo({ top: Math.max(0, top), behavior: 'smooth' });
        }
        window.history.replaceState(null, '', `${window.location.pathname}${window.location.search}#${id}`);
      },
    };
  }

  const [rawTarget, hash = ''] = href.split('#');
  const resolved = resolveRelPosix(currentPath, decodeURIComponent(rawTarget));
  if (/\.(mdx|md|markdown)$/i.test(resolved)) {
    return {
      resolvedHref: `?file=${encodeURIComponent(resolved)}${hash ? `#${hash}` : ''}`,
      isExternal: false,
      onClick: (e) => {
        if (e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
        e.preventDefault();
        onNavigate(resolved, hash);
      },
    };
  }

  return {
    resolvedHref: `/__mdxview/raw?path=${encodeURIComponent(resolved)}`,
    isExternal: true,
    onClick: undefined,
  };
}

/* ── 1. Starlight Standard Components (Flexoki CSS-driven, zero inline hex) */

const ASIDE_DEFAULT_TITLES = { note: 'Note', tip: 'Tip', caution: 'Caution', danger: 'Danger' };

export function Aside({ type = 'note', title, children }) {
  const kind = ASIDE_DEFAULT_TITLES[type] ? type : 'note';
  const heading = title || ASIDE_DEFAULT_TITLES[kind];
  return (
    <aside className={`sl-aside sl-aside--${kind}`}>
      <p className="sl-aside__title">
        <AsideIcon type={kind} />
        <span>{heading}</span>
      </p>
      <div className="sl-aside__content">{children}</div>
    </aside>
  );
}

// Clean alias for <Callout type="important|warn|danger|decision|info">
export function Callout({ type = 'note', title, children }) {
  const map = { important: 'note', info: 'note', decision: 'tip', warn: 'caution', danger: 'danger', note: 'note', tip: 'tip', caution: 'caution' };
  return <Aside type={map[type] || 'note'} title={title}>{children}</Aside>;
}

const BADGE_VARIANT_MAP = {
  default: 'default',
  note: 'note',
  info: 'note',
  tip: 'tip',
  caution: 'caution',
  warn: 'caution',
  danger: 'danger',
  bad: 'danger',
  success: 'success',
  ok: 'success',
  neutral: 'neutral',
};

export function Badge({ text, variant, tone, size = 'small', children }) {
  const v = BADGE_VARIANT_MAP[variant || tone || 'default'] || 'default';
  const s = size === 'large' || size === 'medium' ? size : 'small';
  return <span className={`sl-badge sl-badge--${v} sl-badge--${s}`}>{text ?? children}</span>;
}

export function CardGrid({ stagger = false, cols, children }) {
  const cls = [
    'sl-card-grid',
    stagger ? 'sl-card-grid--stagger' : '',
    cols === 2 ? 'sl-card-grid--cols-2' : '',
    cols === 3 ? 'sl-card-grid--cols-3' : '',
  ].filter(Boolean).join(' ');
  return <div className={cls}>{children}</div>;
}

export const Grid = ({ cols = 2, children }) => <CardGrid cols={cols}>{children}</CardGrid>;

export function Card({ title, icon, badge, tone, variant, href, children }) {
  const link = useSmartLink(href);
  const iconEl = icon && CARD_ICONS[icon] ? <span className="sl-card__icon">{CARD_ICONS[icon]}</span> : null;
  return (
    <div className="sl-card">
      {(title || badge) && (
        <div className="sl-card__head">
          {title && (href ? (
            <a
              className="sl-card__title"
              href={link.resolvedHref}
              onClick={link.onClick}
              target={link.isExternal ? '_blank' : undefined}
              rel={link.isExternal ? 'noopener noreferrer' : undefined}
            >
              {iconEl}
              <span>{title} →</span>
            </a>
          ) : (
            <span className="sl-card__title">
              {iconEl}
              <span>{title}</span>
            </span>
          ))}
          {badge && <Badge text={badge} variant={variant || tone || 'neutral'} />}
        </div>
      )}
      <div className="sl-card__body">{children}</div>
    </div>
  );
}

export function LinkCard({ title, description, href }) {
  const link = useSmartLink(href);
  return (
    <a
      className="sl-link-card"
      href={link.resolvedHref}
      onClick={link.onClick}
      target={link.isExternal ? '_blank' : undefined}
      rel={link.isExternal ? 'noopener noreferrer' : undefined}
    >
      <div>
        <div className="sl-link-card__title">{title}</div>
        {description && <div className="sl-link-card__desc">{description}</div>}
      </div>
      <span className="sl-link-card__arrow" aria-hidden="true">→</span>
    </a>
  );
}

export function LinkButton({ href, variant = 'primary', children }) {
  const link = useSmartLink(href);
  const v = variant === 'secondary' || variant === 'minimal' ? variant : 'primary';
  return (
    <a
      className={`sl-link-button sl-link-button--${v}`}
      href={link.resolvedHref}
      onClick={link.onClick}
      target={link.isExternal ? '_blank' : undefined}
      rel={link.isExternal ? 'noopener noreferrer' : undefined}
    >
      {children}
    </a>
  );
}

export function TabItem({ children }) {
  return <>{children}</>;
}

export function Tabs({ syncKey, children }) {
  const { currentPath, syncedTabs, setSyncedTab, localTabs, setLocalTab } = useContext(ViewerContext);
  const items = React.Children.toArray(children).filter(
    (child) => React.isValidElement(child) && child.props && child.props.label
  );
  const labels = items.map((c) => String(c.props.label));
  const localKey = `${currentPath}::${labels.join('|')}`;

  const persistedValue = syncKey ? syncedTabs[syncKey] : localTabs[localKey];
  const activeLabel =
    persistedValue && labels.includes(persistedValue)
      ? persistedValue
      : labels[0] || '';

  const selectTab = (label) => {
    if (syncKey) {
      setSyncedTab(syncKey, label);
    } else {
      setLocalTab(localKey, label);
    }
  };

  const activeItem = items.find((c) => String(c.props.label) === activeLabel) || items[0];

  return (
    <div className="sl-tabs">
      <div className="sl-tabs__bar" role="tablist">
        {items.map((item) => {
          const label = String(item.props.label);
          const isActive = label === activeLabel;
          return (
            <button
              key={label}
              type="button"
              role="tab"
              aria-selected={isActive}
              className={`sl-tabs__tab ${isActive ? 'active' : ''}`}
              onClick={() => selectTab(label)}
            >
              {label}
            </button>
          );
        })}
      </div>
      <div className="sl-tabs__panel" role="tabpanel">
        {activeItem ? activeItem.props.children : null}
      </div>
    </div>
  );
}

export function Steps({ children }) {
  return <div className="sl-steps">{children}</div>;
}

export function FileTree({ children }) {
  return <div className="sl-file-tree">{children}</div>;
}

export function Details({ summary, badge, tone, variant, defaultOpen = false, children }) {
  const { currentPath, detailsState, setDetailsOpen } = useContext(ViewerContext);
  const key = `${currentPath}::${String(summary ?? '')}`;
  const isOpen = Object.prototype.hasOwnProperty.call(detailsState, key)
    ? Boolean(detailsState[key])
    : Boolean(defaultOpen);

  return (
    <details
      className="sl-details"
      open={isOpen}
      onToggle={(e) => {
        const nextOpen = e.currentTarget.open;
        if (nextOpen !== isOpen) {
          setDetailsOpen(key, nextOpen);
        }
      }}
    >
      <summary>
        <span className="sl-details__summary-left">{summary}</span>
        {badge && <Badge text={badge} variant={variant || tone || 'neutral'} />}
      </summary>
      <div className="sl-details__body">{children}</div>
    </details>
  );
}

/* ── 2. Technical Architecture Data Components (Theme CSS Classes Only) ─── */

export function MetricGrid({ children }) {
  return <div className="mv-metric-grid">{children}</div>;
}

export function Metric({ label, value, target, status, tone = 'neutral', variant, note }) {
  const t = variant || tone || 'neutral';
  return (
    <div className={`mv-metric mv-metric--${t}`}>
      <div className="mv-metric__head">
        <span className="mv-metric__label">{label}</span>
        {status && <Badge text={status} variant={t} />}
      </div>
      <div className="mv-metric__value">{value}</div>
      {target && <div className="mv-metric__target"><strong>Target:</strong> {target}</div>}
      {note && <div className="mv-metric__note">{note}</div>}
    </div>
  );
}

export function MetricBars({ title, subtitle, children }) {
  return (
    <div className="mv-bars">
      {title && <div className="mv-bars__title">{title}</div>}
      {subtitle && <div className="mv-bars__sub">{subtitle}</div>}
      <div className="mv-bars__list">{children}</div>
    </div>
  );
}

export function BarRow({ label, value, pct, tone = 'info', variant, note }) {
  const t = variant || tone || 'info';
  const clamped = Math.max(2, Math.min(100, pct));
  return (
    <div>
      <div className="mv-bar__head">
        <span className="mv-bar__label">{label}</span>
        <span className="mv-bar__val">{value}</span>
      </div>
      <div className="mv-bar__track">
        <div className={`mv-bar__fill mv-bar__fill--${t}`} style={{ width: `${clamped}%` }} />
      </div>
      {note && <div className="mv-bar__note">{note}</div>}
    </div>
  );
}

export function KeyAnatomy({ title, parts, caption }) {
  return (
    <div className="mv-key-anatomy">
      {title && <div className="mv-key-anatomy__title">{title}</div>}
      <div className="mv-key-anatomy__parts">
        {parts.map((p, idx) => (
          <div key={idx} className={`mv-key-part mv-key-part--${p.variant || p.tone || 'neutral'}`}>
            <div className="mv-key-part__owner">{p.owner}</div>
            <div className="mv-key-part__field">{p.field}</div>
            {p.example && <div className="mv-key-part__ex">{p.example}</div>}
          </div>
        ))}
      </div>
      {caption && <div className="mv-key-anatomy__caption">{caption}</div>}
    </div>
  );
}

/* ── 3. Interactive Diagram Frames (beautiful-mermaid & D2) ─────────────── */

function parseSvgDimensions(svg) {
  if (!svg) return null;
  const openTag = svg.match(/<svg\b[^>]*>/i)?.[0] || '';
  const vb = openTag.match(/\bviewBox=["']\s*[-\d.]+\s+[-\d.]+\s+([\d.]+)\s+([\d.]+)\s*["']/i);
  if (vb) {
    const width = Number(vb[1]);
    const height = Number(vb[2]);
    if (width > 0 && height > 0) return { width, height };
  }
  const wm = openTag.match(/\bwidth=["']([\d.]+)(?:px)?["']/i);
  const hm = openTag.match(/\bheight=["']([\d.]+)(?:px)?["']/i);
  if (wm && hm) {
    const width = Number(wm[1]);
    const height = Number(hm[1]);
    if (width > 0 && height > 0) return { width, height };
  }
  return null;
}

function DiagramFrame({ label, code, svg, error, extraButtons }) {
  const [showSource, setShowSource] = useState(false);
  const [expanded, setExpanded] = useState(false);
  const [zoom, setZoom] = useState(1);
  const [copied, setCopied] = useState(false);
  const bodyRef = useRef(null);
  const dims = useMemo(() => parseSvgDimensions(svg), [svg]);

  useEffect(() => {
    if (!expanded) return;
    const onKey = (e) => { if (e.key === 'Escape') setExpanded(false); };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [expanded]);

  const copySource = async () => {
    try {
      await navigator.clipboard.writeText(code.trim());
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch { /* ignore */ }
  };

  const fitToViewport = () => {
    const el = bodyRef.current;
    if (!el || !dims) {
      setZoom(1);
      return;
    }
    const availW = Math.max(120, el.clientWidth - 56);
    const availH = Math.max(120, el.clientHeight - 56);
    const next = Math.min(1, availW / dims.width, availH / dims.height);
    setZoom(Math.max(0.2, Math.min(3, Number(next.toFixed(2)))));
    el.scrollTo({ left: 0, top: 0 });
  };

  const canvasStyle = dims
    ? {
        width: `${Math.round(dims.width * zoom)}px`,
        height: `${Math.round(dims.height * zoom)}px`,
      }
    : {
        transform: `scale(${zoom})`,
        transformOrigin: 'top left',
      };

  return (
    <>
      <div className="mv-mermaid-card">
        <div className="mv-mermaid-bar">
          <span className="mv-ec__lang">{label}</span>
          <div className="mv-mermaid-actions">
            {extraButtons}
            <button type="button" className="mv-btn" onClick={() => setShowSource((v) => !v)}>
              {showSource ? 'Diagram' : 'Source'}
            </button>
            <button type="button" className="mv-btn" onClick={copySource}>
              {copied ? 'Copied' : 'Copy'}
            </button>
            {!error && svg && (
              <button type="button" className="mv-btn" onClick={() => { setZoom(1); setExpanded(true); }}>
                Expand
              </button>
            )}
          </div>
        </div>
        {showSource ? (
          <pre style={{ margin: 0, padding: '14px 16px', overflowX: 'auto', fontSize: '0.82rem', background: 'var(--bg-code)' }}>
            <code>{code.trim()}</code>
          </pre>
        ) : error ? (
          <div style={{ padding: '14px 16px', color: 'var(--bad)', fontSize: '0.85rem' }}>
            <strong>Diagram render error:</strong> {error}
          </div>
        ) : (
          <div className="mv-mermaid-stage" dangerouslySetInnerHTML={{ __html: svg }} />
        )}
      </div>

      {expanded && (
        <div className="mv-lightbox" onClick={() => setExpanded(false)}>
          <div className="mv-lightbox-bar" onClick={(e) => e.stopPropagation()}>
            <span>{label}</span>
            <div className="mv-mermaid-actions">
              <button type="button" className="mv-btn" onClick={() => setZoom((z) => Math.max(0.2, Number((z - 0.2).toFixed(2))))}>-</button>
              <span className="mono" style={{ fontSize: '0.78rem', minWidth: '46px', textAlign: 'center' }}>{Math.round(zoom * 100)}%</span>
              <button type="button" className="mv-btn" onClick={() => setZoom((z) => Math.min(3, Number((z + 0.2).toFixed(2))))}>+</button>
              <button type="button" className="mv-btn" onClick={fitToViewport}>Fit</button>
              <button type="button" className="mv-btn" onClick={() => { setZoom(1); bodyRef.current?.scrollTo({ left: 0, top: 0 }); }}>Reset</button>
              <button type="button" className="mv-btn" onClick={() => setExpanded(false)}>Close (Esc)</button>
            </div>
          </div>
          <div ref={bodyRef} className="mv-lightbox-body" onClick={(e) => e.stopPropagation()}>
            <div className="mv-lightbox-viewport">
              <div className="mv-lightbox-canvas" style={canvasStyle} dangerouslySetInnerHTML={{ __html: svg }} />
            </div>
          </div>
        </div>
      )}
    </>
  );
}

let mermaidRenderCounter = 0;

const FLEXOKI_EDGE_PALETTE = {
  light: ['#24837B', '#205EA6', '#BC5215', '#5E409D', '#66800B', '#A02F6F', '#AD8301', '#AF3029'],
  dark:  ['#3AA99F', '#4385BE', '#DA702C', '#8B7EC8', '#879A39', '#CE5D97', '#D0A215', '#D14D41'],
};

/**
 * Recolour default connecting edges, arrowheads, and matching edge-label borders
 * in beautiful-mermaid SVGs using the 8-colour Flexoki ink palette.
 * Respects any explicit `linkStyle` colours written by the author.
 */
function colorizeMermaidSvg(svg, theme, uid) {
  if (!svg) return svg;
  const colors = FLEXOKI_EDGE_PALETTE[theme === 'dark' ? 'dark' : 'light'];
  const usedArrow = new Set();
  const usedArrowStart = new Set();
  const usedSeq = new Set();
  const usedSeqOpen = new Set();

  let out = svg;

  // 1. Flowchart / state / class edges (<polyline class="edge" ...>)
  const labelQueues = new Map();
  let edgeIdx = 0;
  out = out.replace(/<polyline\b[^>]*\bclass="edge"[^>]*>/g, (tag) => {
    if (!tag.includes('stroke="var(--_line)"')) return tag;
    const ci = edgeIdx % colors.length;
    const color = colors[ci];
    edgeIdx += 1;

    const from = tag.match(/\bdata-from="([^"]*)"/)?.[1] ?? '';
    const to = tag.match(/\bdata-to="([^"]*)"/)?.[1] ?? '';
    const label = tag.match(/\bdata-label="([^"]*)"/)?.[1] ?? '';
    const key = `${from}\0${to}\0${label}`;
    if (!labelQueues.has(key)) labelQueues.set(key, []);
    labelQueues.get(key).push(color);

    let next = tag
      .replace('stroke="var(--_line)"', `stroke="${color}"`)
      .replace('stroke-width="1"', 'stroke-width="1.5"');

    if (next.includes('marker-end="url(#arrowhead)"')) {
      usedArrow.add(ci);
      next = next.replace('marker-end="url(#arrowhead)"', `marker-end="url(#mv-arr-${uid}-${ci})"`);
    }
    if (next.includes('marker-start="url(#arrowhead-start)"')) {
      usedArrowStart.add(ci);
      next = next.replace('marker-start="url(#arrowhead-start)"', `marker-start="url(#mv-arrs-${uid}-${ci})"`);
    }
    return next;
  });

  // Match flowchart edge-label pills to their wire colour
  if (labelQueues.size > 0) {
    out = out.replace(/<g\b[^>]*\bclass="edge-label"[^>]*>[\s\S]*?<\/g>/g, (group) => {
      const from = group.match(/\bdata-from="([^"]*)"/)?.[1] ?? '';
      const to = group.match(/\bdata-to="([^"]*)"/)?.[1] ?? '';
      const label = group.match(/\bdata-label="([^"]*)"/)?.[1] ?? '';
      const q = labelQueues.get(`${from}\0${to}\0${label}`);
      if (!q || q.length === 0) return group;
      const color = q.shift();
      return group.replace('stroke="var(--_inner-stroke)"', `stroke="${color}"`);
    });
  }

  // 2. Sequence diagram messages (<g class="message" ...>), coloured by sender actor
  const senderColorIdx = new Map();
  out = out.replace(/<g\b[^>]*\bclass="message"[^>]*>[\s\S]*?<\/g>/g, (group) => {
    if (!group.includes('stroke="var(--_line)"')) return group;
    const from = group.match(/\bdata-from="([^"]*)"/)?.[1] ?? '';
    if (!senderColorIdx.has(from)) {
      senderColorIdx.set(from, senderColorIdx.size % colors.length);
    }
    const ci = senderColorIdx.get(from);
    const color = colors[ci];

    let next = group
      .replace('stroke="var(--_line)"', `stroke="${color}"`)
      .replace('stroke-width="1"', 'stroke-width="1.4"');

    if (next.includes('marker-end="url(#seq-arrow)"')) {
      usedSeq.add(ci);
      next = next.replace('marker-end="url(#seq-arrow)"', `marker-end="url(#mv-seq-${uid}-${ci})"`);
    }
    if (next.includes('marker-end="url(#seq-arrow-open)"')) {
      usedSeqOpen.add(ci);
      next = next.replace('marker-end="url(#seq-arrow-open)"', `marker-end="url(#mv-seqo-${uid}-${ci})"`);
    }
    return next;
  });

  // Inject only the coloured markers actually referenced
  const markers = [];
  for (const ci of usedArrow) {
    const c = colors[ci];
    markers.push(`<marker id="mv-arr-${uid}-${ci}" markerWidth="8" markerHeight="5" refX="7" refY="2.5" orient="auto"><polygon points="0 0, 8 2.5, 0 5" fill="${c}" stroke="${c}" stroke-width="0.75" stroke-linejoin="round" /></marker>`);
  }
  for (const ci of usedArrowStart) {
    const c = colors[ci];
    markers.push(`<marker id="mv-arrs-${uid}-${ci}" markerWidth="8" markerHeight="5" refX="1" refY="2.5" orient="auto-start-reverse"><polygon points="8 0, 0 2.5, 8 5" fill="${c}" stroke="${c}" stroke-width="0.75" stroke-linejoin="round" /></marker>`);
  }
  for (const ci of usedSeq) {
    const c = colors[ci];
    markers.push(`<marker id="mv-seq-${uid}-${ci}" markerWidth="8" markerHeight="5" refX="8" refY="2.5" orient="auto-start-reverse"><polygon points="0 0, 8 2.5, 0 5" fill="${c}" /></marker>`);
  }
  for (const ci of usedSeqOpen) {
    const c = colors[ci];
    markers.push(`<marker id="mv-seqo-${uid}-${ci}" markerWidth="8" markerHeight="5" refX="8" refY="2.5" orient="auto-start-reverse"><polyline points="0 0, 8 2.5, 0 5" fill="none" stroke="${c}" stroke-width="1.2" /></marker>`);
  }

  if (markers.length > 0 && out.includes('</defs>')) {
    out = out.replace('</defs>', `${markers.join('')}</defs>`);
  }
  return out;
}

function MermaidBlock({ code }) {
  const { theme, accent } = useContext(ViewerContext);
  const reactId = useId().replace(/[^a-zA-Z0-9]/g, '');
  const [engine, setEngine] = useState('modern');
  const [colorEdges, setColorEdges] = useState(true);
  const [classicSvg, setClassicSvg] = useState('');
  const [classicErr, setClassicErr] = useState(null);

  const accentHex = (FLEXOKI_ACCENTS[accent] || FLEXOKI_ACCENTS.cyan)[theme];

  const modernResult = useMemo(() => {
    try {
      const palette =
        theme === 'dark'
          ? { bg: '#100F0F', fg: '#CECDC3', line: '#878580', accent: accentHex, muted: '#878580', surface: '#1C1B1A', border: '#403E3C', padding: 36, font: '-apple-system, BlinkMacSystemFont, Inter, Segoe UI, sans-serif' }
          : { bg: '#FFFCF0', fg: '#100F0F', line: '#6F6E69', accent: accentHex, muted: '#6F6E69', surface: '#F2F0E5', border: '#CECDC3', padding: 36, font: '-apple-system, BlinkMacSystemFont, Inter, Segoe UI, sans-serif' };
      const rawSvg = renderMermaidSVG(code.trim(), palette);
      const svg = colorEdges ? colorizeMermaidSvg(rawSvg, theme, reactId) : rawSvg;
      return { svg, error: null };
    } catch (err) {
      return { svg: '', error: err?.message || String(err) };
    }
  }, [code, theme, accentHex, colorEdges, reactId]);

  const effectiveEngine = engine === 'modern' && !modernResult.error ? 'modern' : 'classic';

  useEffect(() => {
    if (effectiveEngine !== 'classic') return;
    let cancelled = false;
    async function renderClassic() {
      try {
        mermaid.initialize({
          startOnLoad: false,
          securityLevel: 'strict',
          suppressErrorRendering: true,
          theme: theme === 'dark' ? 'dark' : 'base',
          fontFamily: "-apple-system, BlinkMacSystemFont, 'Inter', 'Segoe UI', Roboto, sans-serif",
          flowchart: { htmlLabels: true, curve: 'basis', padding: 14 },
          sequence: { actorMargin: 45, messageMargin: 34, mirrorActors: false },
          themeVariables:
            theme === 'dark'
              ? { background: '#100F0F', primaryColor: '#1C1B1A', primaryTextColor: '#CECDC3', primaryBorderColor: accentHex, lineColor: '#878580', secondaryColor: '#282726', tertiaryColor: '#1C1B1A', noteBkgColor: '#282726', noteTextColor: '#CECDC3', noteBorderColor: '#403E3C' }
              : { background: '#FFFCF0', primaryColor: '#F2F0E5', primaryTextColor: '#100F0F', primaryBorderColor: '#B7B5AC', lineColor: '#6F6E69', secondaryColor: '#E6E4D9', tertiaryColor: '#FFFCF0', noteBkgColor: '#F2F0E5', noteTextColor: '#100F0F', noteBorderColor: '#CECDC3' },
        });
        mermaidRenderCounter += 1;
        const id = `mv-mmd-${reactId}-${mermaidRenderCounter}`;
        try {
          const { svg: renderedSvg } = await mermaid.render(id, code.trim());
          if (!cancelled) { setClassicSvg(renderedSvg); setClassicErr(null); }
        } catch (renderErr) {
          document.getElementById(id)?.remove();
          document.getElementById(`d${id}`)?.remove();
          throw renderErr;
        }
      } catch (err) {
        if (!cancelled) setClassicErr(err?.message || String(err));
      }
    }
    renderClassic();
    return () => { cancelled = true; };
  }, [code, theme, accentHex, reactId, effectiveEngine]);

  return (
    <DiagramFrame
      label={effectiveEngine === 'modern' ? 'diagram · beautiful-mermaid' : 'diagram · mermaid classic'}
      code={code}
      svg={effectiveEngine === 'modern' ? modernResult.svg : classicSvg}
      error={effectiveEngine === 'modern' ? modernResult.error : classicErr}
      extraButtons={
        !modernResult.error && (
          <>
            {effectiveEngine === 'modern' && (
              <button
                type="button"
                className={`mv-btn ${colorEdges ? 'active' : ''}`}
                title="Toggle multi-colour connecting edges"
                onClick={() => setColorEdges((v) => !v)}
              >
                {colorEdges ? 'Color lines' : 'Mono lines'}
              </button>
            )}
            <button type="button" className="mv-btn" onClick={() => setEngine((e) => (e === 'modern' ? 'classic' : 'modern'))}>
              {engine === 'modern' ? 'Classic' : 'Modern'}
            </button>
          </>
        )
      }
    />
  );
}

function D2Block({ code }) {
  const { theme } = useContext(ViewerContext);
  const [sketch, setSketch] = useState(false);
  const [svg, setSvg] = useState('');
  const [error, setError] = useState(null);

  useEffect(() => {
    let cancelled = false;
    fetch('/__mdxview/d2', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ code: code.trim(), theme, sketch }),
    })
      .then(async (res) => {
        const text = await res.text();
        if (!res.ok) throw new Error(text || `D2 render failed (${res.status})`);
        if (!cancelled) { setSvg(text); setError(null); }
      })
      .catch((err) => { if (!cancelled) setError(err?.message || String(err)); });
    return () => { cancelled = true; };
  }, [code, theme, sketch]);

  return (
    <DiagramFrame
      label={sketch ? 'diagram · d2 (sketch)' : 'diagram · d2'}
      code={code}
      svg={svg}
      error={error}
      extraButtons={
        <button type="button" className={`mv-btn ${sketch ? 'active' : ''}`} onClick={() => setSketch((s) => !s)}>
          Sketch
        </button>
      }
    />
  );
}

/* ── 4. Expressive Code Block (title, terminal frame, ins/del/mark lines) ─ */

function parseRangeSet(spec) {
  const set = new Set();
  if (!spec) return set;
  for (const part of spec.split(',')) {
    const trimmed = part.trim();
    const range = trimmed.match(/^(\d+)\s*-\s*(\d+)$/);
    if (range) {
      const a = Number(range[1]);
      const b = Number(range[2]);
      for (let i = Math.min(a, b); i <= Math.max(a, b); i++) set.add(i);
    } else if (/^\d+$/.test(trimmed)) {
      set.add(Number(trimmed));
    }
  }
  return set;
}

function parseCodeMeta(meta = '', lang = '') {
  const titleMatch = meta.match(/title=(?:"([^"]+)"|'([^']+)'|(\S+))/);
  const title = titleMatch ? (titleMatch[1] || titleMatch[2] || titleMatch[3]) : '';
  const frameMatch = meta.match(/frame=(?:"([^"]+)"|'([^']+)'|(\S+))/);
  const explicitFrame = frameMatch ? (frameMatch[1] || frameMatch[2] || frameMatch[3]) : '';
  const isTerminal = explicitFrame === 'terminal' || (!explicitFrame && !title && ['bash', 'sh', 'zsh', 'shell', 'console'].includes(lang));

  const insMatch = meta.match(/ins=\{([^}]+)\}/);
  const delMatch = meta.match(/del=\{([^}]+)\}/);
  const markMatch = meta.match(/(?:mark=|\s|^)\{([^}]+)\}/);

  return {
    title,
    isTerminal,
    ins: parseRangeSet(insMatch?.[1]),
    del: parseRangeSet(delMatch?.[1]),
    mark: parseRangeSet(markMatch?.[1]),
  };
}

function CodeBlock({ code, language, meta }) {
  const [copied, setCopied] = useState(false);
  const parsed = useMemo(() => parseCodeMeta(meta, language), [meta, language]);

  const rawLines = code.split('\n');
  const hasDiff = parsed.ins.size > 0 || parsed.del.size > 0;
  const hasLineMarks = hasDiff || parsed.mark.size > 0;

  const highlightedLines = useMemo(() => {
    return rawLines.map((line) => {
      try {
        if (language && hljs.getLanguage(language)) {
          return hljs.highlight(line, { language, ignoreIllegals: true }).value;
        }
      } catch { /* fallback to plain */ }
      return null;
    });
  }, [code, language]);

  const onCopy = async () => {
    try {
      await navigator.clipboard.writeText(code);
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch { /* ignore */ }
  };

  return (
    <div className="mv-ec">
      <div className="mv-ec__header">
        <div className="mv-ec__header-left">
          {parsed.isTerminal && (
            <span className="mv-ec__dots" aria-hidden="true"><span /><span /><span /></span>
          )}
          {parsed.title ? (
            <span className="mv-ec__title">{parsed.title}</span>
          ) : (
            <span className="mv-ec__lang">{parsed.isTerminal ? (language || 'terminal') : (language || 'text')}</span>
          )}
        </div>
        <button type="button" className="mv-btn" onClick={onCopy}>
          {copied ? 'Copied' : 'Copy'}
        </button>
      </div>
      <pre>
        <code className={language ? `hljs language-${language}` : undefined}>
          {rawLines.map((line, i) => {
            const ln = i + 1;
            const kind = parsed.ins.has(ln) ? 'ins' : parsed.del.has(ln) ? 'del' : parsed.mark.has(ln) ? 'mark' : '';
            const html = highlightedLines[i];
            return (
              <span key={i} className={`mv-ec-line ${kind ? `mv-ec-line--${kind}` : ''}`}>
                {hasDiff && <span className="mv-ec-gutter">{kind === 'ins' ? '+' : kind === 'del' ? '-' : ' '}</span>}
                {html !== null ? (
                  <span dangerouslySetInnerHTML={{ __html: html || ' ' }} />
                ) : (
                  line || ' '
                )}
              </span>
            );
          })}
        </code>
      </pre>
    </div>
  );
}

/* ── 5. HTML / Markdown Element Overrides ───────────────────────────────── */

function PreOverride({ children, ...rest }) {
  const child = React.Children.only(children);
  if (React.isValidElement(child) && child.props) {
    const cls = String(child.props.className || '');
    const match = cls.match(/language-([\w-]+)/);
    const lang = match ? match[1].toLowerCase() : '';
    const meta = String(child.props['data-meta'] || '');
    const text = typeof child.props.children === 'string'
      ? child.props.children.replace(/\n$/, '')
      : '';

    if (lang === 'mermaid') return <MermaidBlock code={text} />;
    if (lang === 'd2') return <D2Block code={text} />;
    return <CodeBlock code={text} language={lang} meta={meta} />;
  }
  return <pre {...rest}>{children}</pre>;
}

function AsideElementOverride({ children, ...rest }) {
  const kind = rest['data-aside-type'];
  if (kind) {
    return <Aside type={kind} title={rest['data-aside-title'] || undefined}>{children}</Aside>;
  }
  return <aside {...rest}>{children}</aside>;
}

function TableOverride({ children, ...rest }) {
  return (
    <div className="mv-table-wrap">
      <table {...rest}>{children}</table>
    </div>
  );
}

function makeHeading(Tag) {
  return function HeadingWithAnchor({ id, children, ...rest }) {
    return (
      <Tag id={id} {...rest}>
        {id && <a className="mv-heading-anchor" href={`#${id}`} aria-label="Section link">#</a>}
        {children}
      </Tag>
    );
  };
}

function AnchorOverride({ href = '', children, ...rest }) {
  const link = useSmartLink(href);
  if (!href) return <a {...rest}>{children}</a>;
  return (
    <a
      href={link.resolvedHref}
      onClick={link.onClick}
      target={link.isExternal ? '_blank' : undefined}
      rel={link.isExternal ? 'noopener noreferrer' : undefined}
      {...rest}
    >
      {children}
    </a>
  );
}

function ImageOverride({ src = '', alt = '', ...rest }) {
  const { currentPath } = useContext(ViewerContext);
  if (!src || /^(https?:|data:|\/__mdxview\/)/i.test(src)) {
    return <img src={src} alt={alt} {...rest} />;
  }
  const resolved = resolveRelPosix(currentPath, decodeURIComponent(src));
  return <img src={`/__mdxview/asset?path=${encodeURIComponent(resolved)}`} alt={alt} {...rest} />;
}

export const defaultMdxComponents = {
  // Standard Starlight MDX components (globally available without imports)
  Aside,
  Callout,
  Badge,
  CardGrid,
  Grid,
  Card,
  LinkCard,
  LinkButton,
  Tabs,
  TabItem,
  Steps,
  FileTree,
  Details,
  // Technical architecture data primitives
  MetricGrid,
  Metric,
  MetricBars,
  BarRow,
  KeyAnatomy,
  // Markdown/HTML overrides
  aside: AsideElementOverride,
  pre: PreOverride,
  table: TableOverride,
  a: AnchorOverride,
  img: ImageOverride,
  h1: makeHeading('h1'),
  h2: makeHeading('h2'),
  h3: makeHeading('h3'),
  h4: makeHeading('h4'),
};
