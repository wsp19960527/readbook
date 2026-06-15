export interface FoliateTocItem {
  label: string;
  href: string;
  subitems?: FoliateTocItem[];
}

export interface FoliateRelocateDetail {
  fraction: number;
  cfi?: string;
  tocItem?: { label?: string; href?: string };
  range?: Range;
  index?: number;
}

export interface FoliateViewElement extends HTMLElement {
  open(file: File | Blob | string): Promise<void>;
  close(): void;
  init(options: { lastLocation?: string; showTextStart?: boolean }): Promise<void>;
  goTo(target: string | number | { fraction: number }): Promise<unknown>;
  select(target: string): Promise<void>;
  goLeft(): Promise<void>;
  goRight(): Promise<void>;
  prev(): Promise<void>;
  next(): Promise<void>;
  getCFI(index: number, range: Range): string;
  addAnnotation(annotation: {
    value: string;
    color?: string;
    mark_type?: string;
    note?: string;
  }): Promise<unknown>;
  deleteAnnotation(annotation: { value: string }): Promise<unknown>;
  search(opts: {
    query: string;
    index?: number;
    matchCase?: boolean;
    matchWholeWords?: boolean;
  }): AsyncIterable<unknown>;
  clearSearch(): void;
  book?: {
    toc?: FoliateTocItem[];
    sections?: unknown[];
    metadata?: { title?: string | Record<string, string>; author?: unknown };
    dir?: string;
  };
  renderer?: HTMLElement & {
    setStyles?(css: string): void;
    render?(): void;
    setAttribute(name: string, value: string): void;
    getContents(): Array<{ doc: Document; index: number }>;
  };
  lastLocation?: FoliateRelocateDetail;
}

declare global {
  interface HTMLElementTagNameMap {
    "foliate-view": FoliateViewElement;
  }
}

export {};
