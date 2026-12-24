// Draws Mermaid diagrams. Reads a JSON array of sources on stdin and writes a
// JSON array of { svg } or { error } on stdout, then exits.
//
// The SVGs carry no colours of their own: every colour is a CSS variable that
// page.css sets, so one drawing serves every theme and accent.
import { readFileSync } from 'node:fs';
import { renderMermaidSVG } from 'beautiful-mermaid';

const EDGE_COLOURS = 8;
const attr = (tag, name) => tag.match(new RegExp(`\\b${name}="([^"]*)"`))?.[1] ?? '';

// Gives each edge, its arrowhead and its label border one of eight colours.
// Edges the author coloured with `linkStyle` are left alone.
function colourEdges(svg, uid) {
  const markers = new Map();
  const marker = (kind, colour) => {
    const id = `mv-${kind}-${uid}-${colour}`;
    const fill = `var(--mv-a${colour})`;
    const shapes = {
      arr: `refX="7" orient="auto"><polygon points="0 0, 8 2.5, 0 5" fill="${fill}" stroke="${fill}" stroke-width="0.75" stroke-linejoin="round" />`,
      arrs: `refX="1" orient="auto-start-reverse"><polygon points="8 0, 0 2.5, 8 5" fill="${fill}" stroke="${fill}" stroke-width="0.75" stroke-linejoin="round" />`,
      seq: `refX="8" orient="auto-start-reverse"><polygon points="0 0, 8 2.5, 0 5" fill="${fill}" />`,
      seqo: `refX="8" orient="auto-start-reverse"><polyline points="0 0, 8 2.5, 0 5" fill="none" stroke="${fill}" stroke-width="1.2" />`,
    };
    markers.set(id, `<marker id="${id}" markerWidth="8" markerHeight="5" refY="2.5" ${shapes[kind]}</marker>`);
    return `url(#${id})`;
  };

  const labels = new Map();
  const edgeKey = (tag) => [attr(tag, 'data-from'), attr(tag, 'data-to'), attr(tag, 'data-label')].join('\0');
  let edge = 0;
  let out = svg.replace(/<polyline\b[^>]*\bclass="edge"[^>]*>/g, (tag) => {
    if (!tag.includes('stroke="var(--_line)"')) return tag;
    const colour = edge++ % EDGE_COLOURS;
    const key = edgeKey(tag);
    labels.set(key, [...(labels.get(key) ?? []), colour]);
    return tag
      .replace('stroke="var(--_line)"', `stroke="var(--mv-e${colour})"`)
      .replace('stroke-width="1"', 'stroke-width="1.5"')
      .replace('url(#arrowhead)', () => marker('arr', colour))
      .replace('url(#arrowhead-start)', () => marker('arrs', colour));
  });
  out = out.replace(/<g\b[^>]*\bclass="edge-label"[^>]*>[\s\S]*?<\/g>/g, (group) => {
    const colour = labels.get(edgeKey(group))?.shift();
    return colour === undefined ? group : group.replace('stroke="var(--_inner-stroke)"', `stroke="var(--mv-e${colour})"`);
  });

  // Sequence messages take their sender's colour.
  const senders = new Map();
  out = out.replace(/<g\b[^>]*\bclass="message"[^>]*>[\s\S]*?<\/g>/g, (group) => {
    if (!group.includes('stroke="var(--_line)"')) return group;
    const from = attr(group, 'data-from');
    if (!senders.has(from)) senders.set(from, senders.size % EDGE_COLOURS);
    const colour = senders.get(from);
    return group
      .replace('stroke="var(--_line)"', `stroke="var(--mv-e${colour})"`)
      .replace('stroke-width="1"', 'stroke-width="1.4"')
      .replace('url(#seq-arrow)', () => marker('seq', colour))
      .replace('url(#seq-arrow-open)', () => marker('seqo', colour));
  });
  return markers.size ? out.replace('</defs>', () => `${[...markers.values()].join('')}</defs>`) : out;
}

function draw({ id, code }) {
  try {
    const svg = renderMermaidSVG(code, { bg: '#fff', fg: '#000', padding: 36 })
      // The library's stylesheet imports a web font and applies to the whole
      // page. page.css carries the same rules, scoped to diagrams.
      .replace(/<style>[\s\S]*?<\/style>/, '')
      .replace(/(<svg\b[^>]*?) style="[^"]*"/, '$1 class="mv-mmd"');
    return { svg: colourEdges(svg, id) };
  } catch (err) {
    return { error: err?.message || String(err) };
  }
}

process.stdout.write(JSON.stringify(JSON.parse(readFileSync(0, 'utf8')).map(draw)));
