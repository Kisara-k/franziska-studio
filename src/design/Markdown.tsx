// Renders the character's replies. Markup becomes elements; nothing is inserted as HTML.
import { type ReactNode, memo } from "react";
import { type Block, type Inline, parseBlocks } from "./mdparse";
import "./markdown.css";

function inline(nodes: Inline[], key = ""): ReactNode[] {
  return nodes.map((node, i) => {
    const k = `${key}${i}`;
    switch (node.t) {
      case "text":
        return node.v;
      case "code":
        return <code key={k}>{node.v}</code>;
      case "strong":
        return <strong key={k}>{inline(node.c, `${k}.`)}</strong>;
      case "em":
        return <em key={k}>{inline(node.c, `${k}.`)}</em>;
      case "del":
        return <del key={k}>{inline(node.c, `${k}.`)}</del>;
      case "link":
        // Shown with its address and not navigable: a reply cannot take the window elsewhere.
        return (
          <span key={k} className="md-link" title={node.href}>
            {inline(node.c, `${k}.`)}
          </span>
        );
    }
  });
}

function blocks(nodes: Block[], key = ""): ReactNode[] {
  return nodes.map((node, i) => {
    const k = `${key}${i}`;
    switch (node.t) {
      case "p":
        return <p key={k}>{inline(node.c)}</p>;
      case "h": {
        const Tag = `h${Math.min(node.level + 2, 6)}` as "h3";
        return (
          <Tag key={k} className={`md-h md-h${node.level}`}>
            {inline(node.c)}
          </Tag>
        );
      }
      case "code":
        return (
          <pre key={k}>
            <code>{node.v}</code>
          </pre>
        );
      case "quote":
        return <blockquote key={k}>{blocks(node.c, `${k}.`)}</blockquote>;
      case "hr":
        return <hr key={k} />;
      case "list": {
        const items = node.items.map((item, j) => {
          // A one-paragraph item is shown without paragraph spacing.
          const only = item.length === 1 && item[0].t === "p" ? item[0] : null;
          return <li key={j}>{only ? inline(only.c) : blocks(item, `${k}.${j}.`)}</li>;
        });
        return node.ordered ? (
          <ol key={k} start={node.start}>
            {items}
          </ol>
        ) : (
          <ul key={k}>{items}</ul>
        );
      }
    }
  });
}

export const Markdown = memo(function Markdown(props: { text: string; className?: string }) {
  return <div className={`md selectable ${props.className ?? ""}`}>{blocks(parseBlocks(props.text))}</div>;
});
