import type { ReaderTheme } from "../../types";

export function buildReaderCss(options: {
  lineHeight: number;
  fontSize: number;
  theme: ReaderTheme;
}): string {
  const { lineHeight, fontSize, theme } = options;
  const colors =
    theme === "dark"
      ? { fg: "#f2f2f2", bg: "#1c1c1e", link: "#90caf9" }
      : theme === "sepia"
        ? { fg: "#3d2b1f", bg: "#f4ecd8", link: "#5c4033" }
        : { fg: "#1a1a1a", bg: "#faf9f7", link: "#2f5d50" };

  return `
    @namespace epub "http://www.idpf.org/2007/ops";
    html {
      color-scheme: ${theme === "dark" ? "dark" : "light"};
      background: ${colors.bg} !important;
      color: ${colors.fg} !important;
      font-size: ${fontSize}px !important;
    }
    body {
      background: ${colors.bg} !important;
      color: ${colors.fg} !important;
    }
    a:link { color: ${colors.link}; }
    html, body {
      line-height: ${lineHeight} !important;
    }
    p, li, blockquote, dd, div, span, h1, h2, h3, h4, h5, h6, td, th, pre {
      line-height: ${lineHeight} !important;
      text-align: start;
      -webkit-hyphens: auto;
      hyphens: auto;
    }
    pre { white-space: pre-wrap !important; }
    ::selection {
      background: rgba(244, 208, 63, 0.45);
      color: inherit;
    }
  `;
}

export function buildThemeFilter(_theme: ReaderTheme): string | null {
  // foliate-view 使用 closed shadow，外部 ::part(filter) 无法生效；主题由 buildReaderCss 注入
  return null;
}
