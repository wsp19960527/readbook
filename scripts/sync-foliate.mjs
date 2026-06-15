import { cpSync, existsSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const src = join(process.cwd(), "vendor", "foliate-js");
const dest = join(process.cwd(), "public", "foliate-js");
const polyfillPath = join(process.cwd(), "scripts", "map-getOrInsertComputed-polyfill.js");
const polyfillMarker = "readbook-map-getOrInsertComputed-polyfill";

if (!existsSync(src)) {
  console.error(
    "[sync-foliate] vendor/foliate-js not found. Run: git submodule update --init --recursive",
  );
  process.exit(1);
}

if (existsSync(dest)) {
  rmSync(dest, { recursive: true, force: true });
}

cpSync(src, dest, {
  recursive: true,
  filter: (path) =>
    !path.includes(`${src}/tests`) &&
    !path.includes(`${src}/.github`) &&
    !path.endsWith("package-lock.json"),
});

function patchPdfJs(relativePath) {
  const filePath = join(dest, relativePath);
  if (!existsSync(filePath)) return;

  const content = readFileSync(filePath, "utf8");
  if (content.includes(polyfillMarker)) return;

  const polyfill = readFileSync(polyfillPath, "utf8").replace(
    "// PDF.js 5.x",
    `// ${polyfillMarker}\n// PDF.js 5.x`,
  );
  writeFileSync(filePath, `${polyfill}\n${content}`);
}

patchPdfJs("vendor/pdfjs/pdf.mjs");
patchPdfJs("vendor/pdfjs/pdf.worker.mjs");
patchFoliatePdfToc(join(dest, "pdf.js"));
patchFoliatePaginatorLayout(join(dest, "paginator.js"));
patchFoliateScrolledMode(join(dest, "paginator.js"));
patchFoliateFlowSwitch(join(dest, "paginator.js"));
patchFoliateSelectionProgress(join(dest, "paginator.js"));
patchFoliateViewHost(join(dest, "view.js"));
patchFoliateSelectionRelocate(join(dest, "view.js"));

console.log(
  "[sync-foliate] copied vendor/foliate-js → public/foliate-js (layout + PDF patches applied)",
);

function patchFoliatePdfToc(filePath) {
  if (!existsSync(filePath)) return;

  let content = readFileSync(filePath, "utf8");
  const marker = "readbook-pdf-toc-patch";
  if (content.includes(marker)) return;

  const oldBlock = `const makeTOCItem = item => ({
    label: item.title,
    href: JSON.stringify(item.dest),
    subitems: item.items.length ? item.items.map(makeTOCItem) : null,
})`;

  const newBlock = `// ${marker}
const makeTOCItem = item => {
    const children = item.items?.length ? item.items.map(makeTOCItem).filter(Boolean) : null
    if (item.dest == null && !children?.length) return null
    return {
        label: (item.title ?? '').trim() || 'Untitled',
        href: item.dest != null ? JSON.stringify(item.dest) : '',
        subitems: children,
    }
}`;

  if (content.includes(oldBlock)) {
    content = content.replace(oldBlock, newBlock);
  }

  content = content.replace(
    "book.toc = outline?.map(makeTOCItem)",
    "book.toc = outline?.map(makeTOCItem).filter(Boolean)",
  );

  writeFileSync(filePath, content);
}

function patchFoliatePaginatorLayout(filePath) {
  if (!existsSync(filePath)) return;

  let content = readFileSync(filePath, "utf8");
  const marker = "readbook-paginator-layout-patch-v2";
  if (content.includes(marker)) return;

  const rowVariants = [
    `            grid-template-rows:
                minmax(var(--_margin), 1fr)
                minmax(0, var(--_max-height))
                minmax(var(--_margin), 1fr);`,
    `            /* readbook-paginator-layout-patch: fixed margins, content fills remaining height */
            grid-template-rows:
                var(--_margin)
                minmax(0, 1fr)
                var(--_margin);`,
  ];
  const newRows = `            /* ${marker} */
            grid-template-rows: 1fr;`;

  for (const rows of rowVariants) {
    if (content.includes(rows)) {
      content = content.replace(rows, newRows);
      break;
    }
  }

  content = content.replace(
    `        #container {
            grid-column: 2 / 5;
            grid-row: 2;
            overflow: hidden;
        }`,
    `        #container {
            grid-column: 1 / -1;
            grid-row: 1;
            overflow: hidden;
            display: flex;
            flex-direction: column;
            min-height: 0;
            height: 100%;
        }`,
  );

  content = content.replace(
    `        #header, #footer {
            display: grid;
            height: var(--_margin);
        }`,
    `        #header, #footer {
            display: none;
        }`,
  );

  content = content.replace(
    `            justifyContent: 'center',
            alignItems: 'center',`,
    `            justifyContent: 'flex-start',
            alignItems: 'stretch',`,
  );

  content = content.replace(
    `            flex: '0 0 auto',
            width: '100%', height: '100%',`,
    `            flex: '1 1 auto',
            minHeight: '0',
            width: '100%', height: '100%',`,
  );

  content = content.replace(
    `        const { width, height } = this.#container.getBoundingClientRect()`,
    `        const { width, height } = this.#top.getBoundingClientRect()`,
  );

  writeFileSync(filePath, content);
}

function patchFoliateScrolledMode(filePath) {
  if (!existsSync(filePath)) return;

  let content = readFileSync(filePath, "utf8");
  const marker = "readbook-scrolled-mode-patch-v5";
  if (content.includes(marker)) return;

  content = content.replace(
    `    render(layout) {
        if (!layout) return
        this.#column = layout.flow !== 'scrolled'
        this.#layout = layout
        if (this.#column) this.columnize(layout)
        else this.scrolled(layout)
    }`,
    `    render(layout) {
        if (!layout) return
        this.#column = layout.flow !== 'scrolled'
        this.#layout = layout
        if (this.#column) {
            // ${marker}: paginated flex child fills viewport
            Object.assign(this.#element.style, {
                flex: '1 1 auto',
                minHeight: '0',
                height: '100%',
                overflow: 'hidden',
            })
            this.columnize(layout)
        } else {
            // ${marker}: block-flow child must not shrink inside flex #container
            Object.assign(this.#element.style, {
                flex: 'none',
                boxSizing: 'border-box',
                width: '100%',
                height: 'auto',
                minHeight: 'auto',
                maxWidth: '100%',
                padding: '0',
                overflowX: 'hidden',
                overflowY: 'visible',
            })
            Object.assign(this.#iframe.style, {
                width: '100%',
                height: 'auto',
                maxWidth: '100%',
                display: 'block',
                overflowX: 'hidden',
                border: '0',
            })
            this.scrolled(layout)
        }
    }`,
  );

  content = content.replace(
    `        setStylesImportant(doc.documentElement, {
            'box-sizing': 'border-box',
            'padding': vertical ? \`\${gap}px 0\` : \`0 \${gap}px\`,
            'column-width': 'auto',
            'height': 'auto',
            'width': 'auto',
        })
        setStylesImportant(doc.body, {
            [vertical ? 'max-height' : 'max-width']: \`\${columnWidth}px\`,
            'margin': 'auto',
        })`,
    `        setStylesImportant(doc.documentElement, {
            'box-sizing': 'border-box',
            'padding': vertical ? \`\${gap}px 0\` : \`0 \${gap}px\`,
            'column-width': 'auto',
            'column-count': 'auto',
            'height': 'auto',
            'width': '100%',
            'max-width': '100%',
            'overflow-x': 'hidden',
            'overflow-wrap': 'break-word',
        })
        setStylesImportant(doc.body, {
            [vertical ? 'max-height' : 'max-width']: \`\${columnWidth}px\`,
            'width': '100%',
            'max-width': '100%',
            'margin': '0 auto',
            'overflow-x': 'hidden',
        })`,
  );

  content = content.replace(
    `        :host([flow="scrolled"]) #container {
            grid-column: 1 / -1;
            grid-row: 1 / -1;
            overflow: auto;
        }`,
    `        :host([flow="scrolled"]) #top {
            grid-template-columns: 1fr;
        }
        :host([flow="scrolled"]) #container {
            grid-column: 1;
            grid-row: 1;
            overflow-x: hidden;
            overflow-y: auto;
            display: block;
        }`,
  );

  content = content.replace(
    `            const contentSize = documentElement.getBoundingClientRect()[side]
            const expandedSize = contentSize`,
    `            const doc = this.document
            const contentSize = Math.max(
                documentElement.scrollHeight,
                doc.body?.scrollHeight ?? 0,
                documentElement.getBoundingClientRect()[side],
                doc.body?.getBoundingClientRect?.()?.[side] ?? 0,
            )
            const expandedSize = contentSize // ${marker}`,
  );

  content = content.replace(
    `    #scrollPrev(distance) {
        if (!this.#view) return true
        if (this.scrolled) {
            if (this.start > 0) return this.#scrollTo(
                Math.max(0, this.start - (distance ?? this.size)), null, true)
            return true
        }`,
    `    #scrollPrev(distance) {
        if (!this.#view) return true
        if (this.scrolled) {
            const el = this.#container
            const { scrollProp } = this
            if (el[scrollProp] > 0) return this.#scrollTo(
                Math.max(0, el[scrollProp] - (distance ?? this.size)), null, true)
            return true
        }`,
  );

  content = content.replace(
    `    #scrollNext(distance) {
        if (!this.#view) return true
        if (this.scrolled) {
            if (this.viewSize - this.end > 2) return this.#scrollTo(
                Math.min(this.viewSize, distance ? this.start + distance : this.end), null, true)
            return true
        }`,
    `    #scrollNext(distance) {
        if (!this.#view) return true
        if (this.scrolled) {
            const el = this.#container
            const { scrollProp } = this
            const maxScroll = this.#scrolledExtent()
            const pos = el[scrollProp]
            if (pos < maxScroll - 2) return this.#scrollTo(
                Math.min(maxScroll, distance ? pos + distance : pos + this.size),
                null, true)
            return true
        }`,
  );

  content = content.replace(
    `        this.addEventListener('load', ({ detail: { doc } }) => {
            doc.addEventListener('touchstart', this.#onTouchStart.bind(this), opts)
            doc.addEventListener('touchmove', this.#onTouchMove.bind(this), opts)
            doc.addEventListener('touchend', this.#onTouchEnd.bind(this))
        })`,
    `        this.addEventListener('load', ({ detail: { doc } }) => {
            doc.addEventListener('touchstart', this.#onTouchStart.bind(this), opts)
            doc.addEventListener('touchmove', this.#onTouchMove.bind(this), opts)
            doc.addEventListener('touchend', this.#onTouchEnd.bind(this))
            // ${marker}: wheel over iframe does not bubble to #container
            doc.addEventListener('wheel', e => {
                if (!this.scrolled) return
                const el = this.#container
                const { scrollProp } = this
                const maxScroll = this.#scrolledExtent()
                const prev = el[scrollProp]
                if (maxScroll <= 0) {
                    if (e.deltaY > 0) {
                        const nextIndex = this.#adjacentIndex(1)
                        if (nextIndex != null) void this.#goTo({ index: nextIndex, anchor: () => 0 })
                    } else if (e.deltaY < 0) {
                        const prevIndex = this.#adjacentIndex(-1)
                        if (prevIndex != null) void this.#goTo({ index: prevIndex, anchor: () => 1 })
                    }
                    e.preventDefault()
                    return
                }
                const next = Math.max(0, Math.min(maxScroll, prev + e.deltaY))
                el[scrollProp] = next
                if (next !== prev) this.#afterScroll('scroll')
                else if (e.deltaY > 0 && prev >= maxScroll - 2) {
                    const nextIndex = this.#adjacentIndex(1)
                    if (nextIndex != null) void this.#goTo({ index: nextIndex, anchor: () => 0 })
                } else if (e.deltaY < 0 && prev <= 0) {
                    const prevIndex = this.#adjacentIndex(-1)
                    if (prevIndex != null) void this.#goTo({ index: prevIndex, anchor: () => 1 })
                }
                e.preventDefault()
            }, { passive: false })
        })`,
  );

  content = content.replace(
    `        if (this.scrolled) detail.fraction = this.start / this.viewSize`,
    `        if (this.scrolled) {
            const maxScroll = Math.max(1, this.#scrolledExtent())
            const pos = this.#container[this.scrollProp]
            detail.fraction = maxScroll > 1 ? pos / maxScroll : 0 // ${marker}
        }`,
  );

  content = content.replace(
    `        if (this.scrolled) {
            await this.#scrollTo(anchor * this.viewSize, reason)
            return
        }`,
    `        if (this.scrolled) {
            const maxScroll = this.#scrolledExtent()
            await this.#scrollTo(anchor * maxScroll, reason) // ${marker}
            return
        }`,
  );

  content = content.replace(
    `    render() {
        if (!this.#view) return
        this.#view.render(this.#beforeRender({
            vertical: this.#vertical,
            rtl: this.#rtl,
        }))
        this.#scrollToAnchor(this.#anchor)
    }`,
    `    render() {
        if (!this.#view) return
        const anchor = this.#anchor
        this.#view.render(this.#beforeRender({
            vertical: this.#vertical,
            rtl: this.#rtl,
        }))
        if (this.scrolled) this.#resetScrolledAxes()
        void this.#scrollToAnchor(anchor)
        this.#view?.document?.fonts?.ready?.then(() => {
            this.#view.expand()
            if (this.scrolled) this.#resetScrolledAxes()
            void this.#scrollToAnchor(anchor)
        }) // ${marker}
    }`,
  );

  content = content.replace(
    `    async #display(promise) {
        const { index, src, anchor, onLoad, select } = await promise`,
    `    #scrolledExtent() {
        const el = this.#container
        if (this.#vertical) return Math.max(0, el.scrollWidth - el.clientWidth)
        return Math.max(0, el.scrollHeight - el.clientHeight)
    } // ${marker}
    #resetScrolledAxes() {
        const el = this.#container
        if (this.#vertical) el.scrollTop = 0
        else el.scrollLeft = 0
    } // ${marker}
    async #display(promise) {
        const { index, src, anchor, onLoad, select } = await promise`,
  );

  content = content.replace(
    `        if (reason !== 'selection' && reason !== 'navigation' && reason !== 'anchor')
            this.#anchor = range`,
    `        if (reason !== 'selection' && reason !== 'navigation' && reason !== 'anchor') {
            if (range) this.#anchor = range
            else if (this.scrolled) {
                const maxScroll = this.#scrolledExtent()
                this.#anchor = maxScroll > 0 ? this.#container[this.scrollProp] / maxScroll : 0
            }
        } // ${marker}`,
  );

  writeFileSync(filePath, content);
}

function patchFoliateFlowSwitch(filePath) {
  if (!existsSync(filePath)) return;

  let content = readFileSync(filePath, "utf8");
  const marker = "readbook-flow-switch-patch-v2";
  if (content.includes(marker)) return;

  content = content.replace(
    `            case 'flow':
                this.render()
                break`,
    `            case 'flow': {
                const fromScrolled = _ === 'scrolled'
                const toScrolled = value === 'scrolled'
                if (fromScrolled !== toScrolled) {
                    this.#flowSwitchAnchor = this.#captureReadingAnchor(fromScrolled)
                }
                this.render()
                break
            } // ${marker}`,
  );

  content = content.replace(
    `        const anchor = this.#anchor
        this.#view.render(this.#beforeRender({
            vertical: this.#vertical,
            rtl: this.#rtl,
        }))
        if (this.scrolled) this.#resetScrolledAxes()
        void this.#scrollToAnchor(anchor)
        this.#view?.document?.fonts?.ready?.then(() => {
            this.#view.expand()
            if (this.scrolled) this.#resetScrolledAxes()
            void this.#scrollToAnchor(anchor)
        }) // readbook-scrolled-mode-patch-v5`,
    `        const switchTarget = this.#flowSwitchAnchor
        const anchor = switchTarget ? switchTarget.anchor : this.#anchor
        this.#view.render(this.#beforeRender({
            vertical: this.#vertical,
            rtl: this.#rtl,
        }))
        if (this.scrolled) this.#resetScrolledAxes()
        if (!switchTarget) void this.#scrollToAnchor(anchor)
        this.#view?.document?.fonts?.ready?.then(async () => {
            this.#view.expand()
            if (this.scrolled) this.#resetScrolledAxes()
            await this.#scrollToAnchor(anchor)
            if (switchTarget) {
                this.#anchor = switchTarget.anchor
                this.#flowSwitchAnchor = null
            }
        }) // readbook-scrolled-mode-patch-v5`,
  );

  content = content.replace(
    `    #scrolledExtent() {
        const el = this.#container
        if (this.#vertical) return Math.max(0, el.scrollWidth - el.clientWidth)
        return Math.max(0, el.scrollHeight - el.clientHeight)
    } // readbook-scrolled-mode-patch-v5`,
    `    #flowSwitchAnchor = null
    #captureReadingAnchor(forScrolled) {
        if (!this.#view) return null
        const index = this.#index
        if (forScrolled) {
            const el = this.#container
            const scrollProp = this.#vertical ? 'scrollLeft' : 'scrollTop'
            const maxScroll = this.#vertical
                ? Math.max(0, el.scrollWidth - el.clientWidth)
                : Math.max(0, el.scrollHeight - el.clientHeight)
            return { index, anchor: maxScroll > 0 ? el[scrollProp] / maxScroll : 0 }
        }
        if (typeof this.#anchor === 'number') return { index, anchor: this.#anchor }
        const { pages, page } = this
        if (pages > 2) {
            const textPages = pages - 2
            return { index, anchor: textPages > 0 ? (page - 1) / textPages : 0 }
        }
        if (this.#anchor) return { index, anchor: this.#anchor }
        return null
    } // ${marker}
    #scrolledExtent() {
        const el = this.#container
        if (this.#vertical) return Math.max(0, el.scrollWidth - el.clientWidth)
        return Math.max(0, el.scrollHeight - el.clientHeight)
    } // readbook-scrolled-mode-patch-v5`,
  );

  writeFileSync(filePath, content);
}

function patchFoliateViewHost(filePath) {
  if (!existsSync(filePath)) return;

  let content = readFileSync(filePath, "utf8");
  const marker = "readbook-view-host-patch";
  if (content.includes(marker)) return;

  const needle = `    constructor() {
        super()
        this.history.addEventListener('popstate', ({ detail }) => {`;

  const replacement = `    constructor() {
        super()
        // ${marker}
        const hostStyle = document.createElement('style')
        hostStyle.textContent = ':host{display:block;width:100%;height:100%;min-height:0;overflow:hidden}'
        this.#root.append(hostStyle)
        this.history.addEventListener('popstate', ({ detail }) => {`;

  if (content.includes(needle)) {
    content = content.replace(needle, replacement);
    writeFileSync(filePath, content);
  }
}

function patchFoliateSelectionProgress(filePath) {
  if (!existsSync(filePath)) return;

  let content = readFileSync(filePath, "utf8");
  const marker = "readbook-selection-progress-patch-v6";
  if (content.includes(marker)) return;

  content = content.replace(
    `                if (isPointerSelecting && sel.type === 'Range')
                    checkPointerSelection(range, sel)
                else if (isKeyboardSelecting) {
                    const selRange = sel.getRangeAt(0).cloneRange()
                    const backward = selectionIsBackward(sel)
                    if (!backward) selRange.collapse()
                    this.#scrollToAnchor(selRange)
                }`,
    `                if (isPointerSelecting && sel.type === 'Range') {
                    // ${marker}: selecting must not auto-turn pages
                } else if (isKeyboardSelecting) {
                    const selRange = sel.getRangeAt(0).cloneRange()
                    const backward = selectionIsBackward(sel)
                    if (!backward) selRange.collapse()
                    this.#scrollToAnchor(selRange, 'selection')
                }`,
  );

  content = content.replace(
    `            doc.addEventListener('focusin', e => this.scrolled ? null :
                // NOTE: \`requestAnimationFrame\` is needed in WebKit
                requestAnimationFrame(() => this.#scrollToAnchor(e.target)))`,
    `            doc.addEventListener('focusin', e => this.scrolled ? null :
                // NOTE: \`requestAnimationFrame\` is needed in WebKit
                requestAnimationFrame(() => {
                    const sel = doc.getSelection()
                    if (sel?.rangeCount && !sel.isCollapsed) return
                    this.#scrollToAnchor(e.target)
                })) // ${marker}`,
  );

  writeFileSync(filePath, content);
}

function patchFoliateSelectionRelocate(filePath) {
  if (!existsSync(filePath)) return;

  let content = readFileSync(filePath, "utf8");
  const marker = "readbook-selection-relocate-patch";
  if (content.includes(marker)) return;

  const needle = `    #onRelocate({ reason, range, index, fraction, size }) {
        const progress = this.#sectionProgress?.getProgress(index, fraction, size) ?? {}`;

  const replacement = `    #onRelocate({ reason, range, index, fraction, size }) {
        // ${marker}: selection/anchor scroll must not move reading progress
        if (reason === 'selection' || reason === 'anchor') return
        const progress = this.#sectionProgress?.getProgress(index, fraction, size) ?? {}`;

  if (content.includes(needle)) {
    content = content.replace(needle, replacement);
    writeFileSync(filePath, content);
  } else if (content.includes("if (reason === 'selection') return")) {
    content = content.replace(
      "// readbook-selection-relocate-patch: scrolling to a text selection must not move reading progress\n        if (reason === 'selection') return",
      "// readbook-selection-relocate-patch: selection/anchor scroll must not move reading progress\n        if (reason === 'selection' || reason === 'anchor') return",
    );
    writeFileSync(filePath, content);
  }
}
