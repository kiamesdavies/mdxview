// Everything the page does after it loads: switches, tabs, copying, diagrams
// and live reload. Loaded in <head>, so the theme is set before the first paint.
(() => {
  const root = document.documentElement;
  const $ = (selector, from = document) => from.querySelector(selector);
  const $$ = (selector, from = document) => [...from.querySelectorAll(selector)];
  if (!root.dataset.theme) {
    root.dataset.theme = matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
  }

  addEventListener('DOMContentLoaded', () => {
    const live = 'live' in document.body.dataset;
    const path = document.body.dataset.path;
    const button = (name) => $(`[data-toggle="${name}"]`);

    const save = (change) => {
      if (!live) return;
      fetch('/__mdxview/settings', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(change),
      }).catch(() => {});
    };

    const copy = async (from, text) => {
      try { await navigator.clipboard.writeText(text); } catch { return; }
      const label = from.textContent;
      from.textContent = 'Copied';
      setTimeout(() => { from.textContent = label === 'Copied' ? 'Copy' : label; }, 1500);
    };

    const scrollToId = (id, behavior) => {
      const el = document.getElementById(id);
      if (!el) return;
      for (let panel = el.closest('.sl-tabs__panel[hidden]'); panel; panel = panel.parentElement.closest('.sl-tabs__panel[hidden]')) {
        choose(panel.parentElement, $$(':scope > .sl-tabs__panel', panel.parentElement).indexOf(panel));
      }
      scrollTo({ top: Math.max(0, el.getBoundingClientRect().top + scrollY - 68), behavior });
    };

    /* ── Tabs ── */

    const tabsOf = (tabs) => $$(':scope > .sl-tabs__bar > .sl-tabs__tab', tabs);
    const choose = (tabs, index) => {
      tabsOf(tabs).forEach((tab, i) => {
        tab.classList.toggle('active', i === index);
        tab.setAttribute('aria-selected', i === index);
      });
      $$(':scope > .sl-tabs__panel', tabs).forEach((panel, i) => { panel.hidden = i !== index; });
    };
    const chooseLabel = (tabs, label) => {
      const index = tabsOf(tabs).findIndex((tab) => tab.textContent === label);
      if (index >= 0) choose(tabs, index);
    };
    const pickTab = (tab) => {
      const tabs = tab.closest('.sl-tabs');
      const label = tab.textContent;
      const key = tabs.dataset.sync;
      if (!key) return chooseLabel(tabs, label);
      const top = tab.getBoundingClientRect().top;
      $$('.sl-tabs').filter((t) => t.dataset.sync === key).forEach((t) => chooseLabel(t, label));
      // Panels above may have changed height; keep the tab under the pointer.
      scrollBy({ top: tab.getBoundingClientRect().top - top, behavior: 'instant' });
      save({ syncedTabs: { [key]: label } });
    };

    /* ── Diagrams ── */

    const drawD2 = async (card) => {
      const stage = $('.mv-mermaid-stage', card);
      const show = (message) => {
        stage.innerHTML = '<div class="mv-diagram-error"><strong>Diagram render error:</strong> <span></span></div>';
        $('span', stage).textContent = message;
      };
      if (!live) return show('D2 diagrams are drawn only by a running mdxview.');
      const ask = { code: $('code', card).textContent, theme: root.dataset.theme, sketch: 'sketch' in card.dataset };
      try {
        const res = await fetch('/__mdxview/d2', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(ask) });
        const text = await res.text();
        if (res.ok) stage.innerHTML = text; else show(text);
      } catch (err) { show(err.message); }
    };
    const drawAllD2 = () => $$('[data-diagram="d2"]').forEach(drawD2);

    let closeLightbox = () => {};
    const expand = (card) => {
      const svg = $('.mv-mermaid-stage svg', card);
      if (!svg) return;
      closeLightbox();
      const { width, height } = svg.viewBox.baseVal?.width ? svg.viewBox.baseVal : svg.getBoundingClientRect();
      const box = document.createElement('div');
      box.className = `mv-lightbox${card.classList.contains('mv-mono') ? ' mv-mono' : ''}`;
      box.innerHTML = '<div class="mv-lightbox-bar"><span></span><div class="mv-mermaid-actions">'
        + '<button type="button" class="mv-btn" data-zoom="-">-</button><span class="mono" style="font-size:.78rem;min-width:46px;text-align:center"></span>'
        + '<button type="button" class="mv-btn" data-zoom="+">+</button><button type="button" class="mv-btn" data-zoom="fit">Fit</button>'
        + '<button type="button" class="mv-btn" data-zoom="reset">Reset</button><button type="button" class="mv-btn" data-zoom="close">Close (Esc)</button></div></div>'
        + '<div class="mv-lightbox-body"><div class="mv-lightbox-viewport"><div class="mv-lightbox-canvas"></div></div></div>';
      $('span', box).textContent = $('.mv-ec__lang', card).textContent;
      const [canvas, body] = [$('.mv-lightbox-canvas', box), $('.mv-lightbox-body', box)];
      canvas.append(svg.cloneNode(true));
      let zoom = 1;
      const set = (next) => {
        zoom = Math.min(3, Math.max(0.2, Number(next.toFixed(2))));
        canvas.style.width = `${Math.round(width * zoom)}px`;
        canvas.style.height = `${Math.round(height * zoom)}px`;
        $('.mono', box).textContent = `${Math.round(zoom * 100)}%`;
      };
      const onKey = (e) => { if (e.key === 'Escape') closeLightbox(); };
      closeLightbox = () => { box.remove(); removeEventListener('keydown', onKey); closeLightbox = () => {}; };
      addEventListener('keydown', onKey);
      box.addEventListener('click', (e) => {
        const action = e.target.closest('[data-zoom]')?.dataset.zoom;
        if (action === 'close' || e.target === box) closeLightbox();
        else if (action === '+') set(zoom + 0.2);
        else if (action === '-') set(zoom - 0.2);
        else if (action) {
          set(action === 'reset' ? 1 : Math.min(1, (body.clientWidth - 56) / width, (body.clientHeight - 56) / height));
          body.scrollTo(0, 0);
        }
      });
      document.body.append(box);
      set(1);
    };

    const diagramAction = (from, action) => {
      const card = from.closest('.mv-mermaid-card');
      const source = $('.mv-diagram-source', card);
      if (action === 'copy') copy(from, source.textContent);
      if (action === 'expand') expand(card);
      if (action === 'source') {
        source.hidden = !source.hidden;
        $('.mv-mermaid-stage', card).hidden = !source.hidden;
        from.textContent = source.hidden ? 'Source' : 'Diagram';
      }
      if (action === 'colour') {
        const mono = card.classList.toggle('mv-mono');
        from.classList.toggle('active', !mono);
        from.textContent = mono ? 'Mono lines' : 'Color lines';
      }
      if (action === 'sketch') {
        from.classList.toggle('active', card.toggleAttribute('data-sketch'));
        drawD2(card);
      }
    };

    /* ── Switches in the top bar ── */

    const paintTheme = () => {
      button('theme').textContent = root.dataset.theme === 'dark' ? 'Light' : 'Dark';
      $$('[data-accent-choice]').forEach((s) => s.classList.toggle('active', s.dataset.accentChoice === root.dataset.accent));
    };
    const loadSource = async () => {
      const res = await fetch(`/__mdxview/raw?path=${encodeURIComponent(path)}`, { cache: 'no-store' });
      $('#mv-source code').textContent = res.ok ? await res.text() : '';
    };
    const layout = () => {
      const reading = $('#mv-source').hidden;
      const hasContents = reading && $('.mv-toc-list').childElementCount > 0;
      $('.mv-toc').hidden = !hasContents;
      $('.mv-layout').classList.toggle('no-toc', !hasContents);
      if (button('metadata')) button('metadata').hidden = !$('.mv-frontmatter');
    };
    const toggles = {
      sidebar(from) {
        const hidden = $('.mv-sidebar').toggleAttribute('hidden');
        $('.mv-layout').classList.toggle('no-sidebar', hidden);
        from.classList.toggle('active', !hidden);
        // A single file always starts with the list closed, so there's nothing to remember.
        if ($$('.mv-tree-file').length > 1) save({ sidebarOpen: !hidden });
      },
      metadata(from) {
        const on = from.classList.toggle('active');
        $('.mv-frontmatter').hidden = !on;
        save({ showFrontmatter: on });
      },
      wide(from) {
        const on = from.classList.toggle('active');
        $('.mv-article-wrap').classList.toggle('wide', on);
        from.textContent = on ? 'Standard' : 'Wide';
        save({ wide: on });
      },
      theme() {
        root.dataset.theme = root.dataset.theme === 'dark' ? 'light' : 'dark';
        paintTheme();
        drawAllD2();
        save({ theme: root.dataset.theme });
      },
      async source(from) {
        const on = from.classList.toggle('active');
        from.textContent = on ? 'Rendered' : 'Source';
        if (on) await loadSource();
        $('#mv-source').hidden = !on;
        $('#mv-doc').hidden = on;
        layout();
      },
    };

    /* ── File list ── */

    const fold = (dir, open) => {
      dir.setAttribute('aria-expanded', open);
      $('.mv-tree-caret', dir).textContent = open ? '▾' : '▸';
      dir.nextElementSibling.hidden = !open;
    };
    const filter = () => {
      const query = $('.mv-search').value.trim().toLowerCase();
      $$('.mv-tree-file').forEach((f) => { f.hidden = !f.title.toLowerCase().includes(query); });
      $$('.mv-tree-group').reverse().forEach((group) => {
        const dir = $('.mv-tree-dir', group);
        group.hidden = !$('.mv-tree-file:not([hidden])', group);
        fold(dir, query ? true : dir.classList.contains('has-active'));
      });
    };
    $('.mv-search')?.addEventListener('input', filter);

    /* ── Contents: mark the heading being read ── */

    let spy;
    const watchHeadings = () => {
      spy?.disconnect();
      const links = new Map($$('.mv-toc-link').map((a) => [decodeURIComponent(a.hash.slice(1)), a]));
      spy = new IntersectionObserver((entries) => {
        const seen = entries.filter((e) => e.isIntersecting).sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top)[0];
        if (seen) links.forEach((a, id) => a.classList.toggle('active', id === seen.target.id));
      }, { rootMargin: '-56px 0px -72% 0px' });
      links.forEach((_, id) => { const el = document.getElementById(id); if (el) spy.observe(el); });
    };

    /* ── Live reload: swap the document, keep the reader's place ── */

    const readingAt = () => {
      if (scrollY < 20) return () => scrollTo(0, 0);
      let anchor = null;
      for (const h of $$('.mv-prose :is(h1, h2, h3, h4)[id]').filter((el) => el.offsetParent)) {
        const { top } = h.getBoundingClientRect();
        if (top >= 52 && anchor && top > innerHeight - 80) break;
        anchor = { id: h.id, top };
        if (top >= 52) break;
      }
      const y = scrollY;
      return () => {
        const el = anchor && document.getElementById(anchor.id);
        scrollTo({ top: el ? el.getBoundingClientRect().top + scrollY - anchor.top : y, behavior: 'instant' });
      };
    };
    const detailsKey = (d) => $('summary', d)?.textContent;
    const reload = async () => {
      const res = await fetch(location.href.split('#')[0], { cache: 'no-store' });
      const next = new DOMParser().parseFromString(await res.text(), 'text/html');
      const restore = readingAt();
      const open = new Map($$('.mv-prose details').map((d) => [detailsKey(d), d.open]));
      const tabs = $$('.sl-tabs').map((t) => [tabsOf(t).map((b) => b.textContent).join('|'), $('.active', t)?.textContent]);
      for (const part of ['#mv-doc', '#mv-tree', '.mv-toc-list']) $(part).replaceChildren(...$(part, next).childNodes);
      document.title = next.title;
      $$('.mv-prose details').forEach((d) => { if (open.has(detailsKey(d))) d.open = open.get(detailsKey(d)); });
      $$('.sl-tabs').forEach((t) => {
        const known = tabs.find(([labels]) => labels === tabsOf(t).map((b) => b.textContent).join('|'));
        if (known) chooseLabel(t, known[1]);
      });
      if (!$('#mv-source').hidden) await loadSource();
      if ($('.mv-search').value) filter();
      layout();
      watchHeadings();
      drawAllD2();
      restore();
    };
    const listen = () => {
      const events = new EventSource('/__mdxview/events');
      let lost = false;
      events.onopen = () => { if (lost) reload(); lost = false; };
      events.onerror = () => { lost = true; };
      let busy = Promise.resolve();
      events.onmessage = ({ data }) => {
        const change = JSON.parse(data);
        if (!change.list && !change.paths.includes(path)) return;
        const dot = $('.mv-live-dot');
        dot.classList.add('pulse');
        setTimeout(() => dot.classList.remove('pulse'), 950);
        busy = busy.then(reload).catch(() => {});
      };
    };

    /* ── Clicks ── */

    document.addEventListener('click', (e) => {
      const hit = (selector) => e.target.closest?.(selector);
      let el;
      if ((el = hit('[data-toggle]'))) toggles[el.dataset.toggle](el);
      else if ((el = hit('[data-accent-choice]'))) {
        root.dataset.accent = el.dataset.accentChoice;
        paintTheme();
        save({ accent: root.dataset.accent });
      } else if ((el = hit('.sl-tabs__tab'))) pickTab(el);
      else if ((el = hit('[data-copy]'))) copy(el, $$('.mv-ec-line', el.closest('.mv-ec')).map(lineText).join('\n'));
      else if ((el = hit('.mv-mermaid-card [data-act]'))) diagramAction(el, el.dataset.act);
      else if ((el = hit('.mv-tree-dir'))) fold(el, el.getAttribute('aria-expanded') !== 'true');
      else if ((el = hit('a[href^="#"]')) && !(e.metaKey || e.ctrlKey || e.shiftKey || e.altKey)) {
        e.preventDefault();
        scrollToId(decodeURIComponent(el.hash.slice(1)), 'smooth');
        history.replaceState(null, '', el.hash);
      }
    });
    // Leaves out the + and - marks, which aren't part of the code.
    const lineText = (line) => {
      const text = [...line.childNodes].filter((n) => !n.classList?.contains('mv-ec-gutter')).map((n) => n.textContent).join('');
      return text === ' ' ? '' : text;
    };

    paintTheme();
    layout();
    watchHeadings();
    drawAllD2();
    if (location.hash) scrollToId(decodeURIComponent(location.hash.slice(1)), 'instant');
    if (live) listen();
  });
})();
