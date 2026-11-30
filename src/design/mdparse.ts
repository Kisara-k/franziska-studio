// A small Markdown parser for the character's replies: paragraphs, headings, lists, quotes,
// code blocks, rules and inline emphasis, code and links. It produces a plain tree that the
// component renders as elements, so reply text is never inserted as HTML.

export type Inline =
  | { t: "text"; v: string }
  | { t: "code"; v: string }
  | { t: "strong" | "em" | "del"; c: Inline[] }
  | { t: "link"; href: string; c: Inline[] };

export type Block =
  | { t: "p"; c: Inline[] }
  | { t: "h"; level: number; c: Inline[] }
  | { t: "code"; v: string; lang: string }
  | { t: "quote"; c: Block[] }
  | { t: "list"; ordered: boolean; start: number; items: Block[][] }
  | { t: "hr" };

const INLINE =
  /(`+)([^`]|[^`].*?[^`])\1(?!`)|\[([^\]\n]+)\]\(([^)\s]+)\)|(\*\*|__)(?=\S)(.+?)(?<=\S)\5(?!\*)|~~(?=\S)(.+?)(?<=\S)~~|(\*|_)(?=\S)(.+?)(?<=\S)\8(?![A-Za-z0-9])/s;

export function parseInline(text: string): Inline[] {
  const out: Inline[] = [];
  let rest = text;
  while (rest) {
    const m = INLINE.exec(rest);
    // An underscore inside a word (snake_case) is not emphasis.
    if (m && m[8] === "_" && m.index > 0 && /[A-Za-z0-9]/.test(rest[m.index - 1])) {
      out.push({ t: "text", v: rest.slice(0, m.index + 1) });
      rest = rest.slice(m.index + 1);
      continue;
    }
    if (!m) {
      out.push({ t: "text", v: rest });
      break;
    }
    if (m.index > 0) out.push({ t: "text", v: rest.slice(0, m.index) });
    if (m[1]) out.push({ t: "code", v: m[2] });
    else if (m[3]) out.push({ t: "link", href: m[4], c: parseInline(m[3]) });
    else if (m[5]) out.push({ t: "strong", c: parseInline(m[6]) });
    else if (m[7] !== undefined) out.push({ t: "del", c: parseInline(m[7]) });
    else out.push({ t: "em", c: parseInline(m[9]) });
    rest = rest.slice(m.index + m[0].length);
  }
  // Neighbouring text pieces are merged so the tree stays small.
  return out.reduce<Inline[]>((acc, node) => {
    const last = acc[acc.length - 1];
    if (node.t === "text" && last?.t === "text") last.v += node.v;
    else acc.push(node);
    return acc;
  }, []);
}

const LIST_ITEM = /^(\s*)([-*+]|\d{1,9}[.)])\s+(.*)$/;
const FENCE = /^\s*(```+|~~~+)\s*([\w+-]*)\s*$/;

export function parseBlocks(source: string): Block[] {
  const lines = source.replace(/\r\n?/g, "\n").split("\n");
  const blocks: Block[] = [];
  let i = 0;
  while (i < lines.length) {
    const line = lines[i];
    if (!line.trim()) {
      i++;
      continue;
    }
    const fence = FENCE.exec(line);
    if (fence) {
      const body: string[] = [];
      i++;
      // A fence that is still open (a reply in progress) runs to the end.
      while (i < lines.length && !new RegExp(`^\\s*${fence[1][0]}{${fence[1].length},}\\s*$`).test(lines[i]))
        body.push(lines[i++]);
      i++;
      blocks.push({ t: "code", v: body.join("\n"), lang: fence[2] });
      continue;
    }
    const heading = /^(#{1,6})\s+(.*?)\s*#*\s*$/.exec(line);
    if (heading) {
      blocks.push({ t: "h", level: heading[1].length, c: parseInline(heading[2]) });
      i++;
      continue;
    }
    if (/^\s*([-*_])(\s*\1){2,}\s*$/.test(line)) {
      blocks.push({ t: "hr" });
      i++;
      continue;
    }
    if (/^\s*>/.test(line)) {
      const body: string[] = [];
      while (i < lines.length && /^\s*>/.test(lines[i])) body.push(lines[i++].replace(/^\s*>\s?/, ""));
      blocks.push({ t: "quote", c: parseBlocks(body.join("\n")) });
      continue;
    }
    const first = LIST_ITEM.exec(line);
    if (first) {
      const indent = first[1].length;
      const ordered = /\d/.test(first[2]);
      const items: string[][] = [];
      while (i < lines.length) {
        const item = LIST_ITEM.exec(lines[i]);
        if (item && item[1].length === indent && /\d/.test(item[2]) === ordered) {
          items.push([item[3]]);
          i++;
        } else if (
          items.length &&
          lines[i].trim() &&
          /^\s+/.test(lines[i]) &&
          lines[i].search(/\S/) > indent
        ) {
          // An indented line continues the current item (text or a nested list).
          items[items.length - 1].push(lines[i].slice(Math.min(lines[i].search(/\S/), indent + 2)));
          i++;
        } else if (
          !lines[i].trim() &&
          LIST_ITEM.test(lines[i + 1] ?? "") &&
          (LIST_ITEM.exec(lines[i + 1])?.[1].length ?? 0) >= indent
        ) {
          i++;
        } else {
          break;
        }
      }
      blocks.push({
        t: "list",
        ordered,
        start: ordered ? parseInt(first[2], 10) : 1,
        items: items.map((item) => parseBlocks(item.join("\n"))),
      });
      continue;
    }
    const para: string[] = [];
    while (
      i < lines.length &&
      lines[i].trim() &&
      !FENCE.test(lines[i]) &&
      !/^(#{1,6})\s/.test(lines[i]) &&
      !/^\s*>/.test(lines[i]) &&
      !(para.length && LIST_ITEM.test(lines[i]))
    ) {
      para.push(lines[i++]);
    }
    blocks.push({ t: "p", c: parseInline(para.join("\n")) });
  }
  return blocks;
}

/** The text of a reply with its markup removed, for places that show plain text. */
export function plainText(source: string): string {
  const inline = (nodes: Inline[]): string => nodes.map((n) => ("v" in n ? n.v : inline(n.c))).join("");
  const block = (nodes: Block[]): string =>
    nodes
      .map((n) => {
        if (n.t === "p" || n.t === "h") return inline(n.c);
        if (n.t === "code") return n.v;
        if (n.t === "quote") return block(n.c);
        if (n.t === "list") return n.items.map((item) => block(item)).join("\n");
        return "";
      })
      .filter(Boolean)
      .join("\n");
  return block(parseBlocks(source));
}
