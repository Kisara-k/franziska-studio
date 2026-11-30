import { describe, expect, it } from "vitest";
import { parseBlocks, parseInline, plainText } from "./mdparse";

describe("inline markup", () => {
  it("parses emphasis, code and links, nested", () => {
    expect(parseInline("a **bold *both*** `x*y` [site](https://e.org)")).toEqual([
      { t: "text", v: "a " },
      {
        t: "strong",
        c: [
          { t: "text", v: "bold " },
          { t: "em", c: [{ t: "text", v: "both" }] },
        ],
      },
      { t: "text", v: " " },
      { t: "code", v: "x*y" },
      { t: "text", v: " " },
      { t: "link", href: "https://e.org", c: [{ t: "text", v: "site" }] },
    ]);
  });

  it("leaves ordinary punctuation alone", () => {
    expect(parseInline("2 * 3 = 6, snake_case_name, 5*4")).toEqual([
      { t: "text", v: "2 * 3 = 6, snake_case_name, 5*4" },
    ]);
    expect(parseInline("an unfinished **bold")).toEqual([{ t: "text", v: "an unfinished **bold" }]);
  });
});

describe("blocks", () => {
  it("parses paragraphs, headings, lists and code", () => {
    const tree = parseBlocks(
      "# Plan\n\nFirst line\nsecond line\n\n1. one\n2. two\n   - inner\n\n```js\nlet a = 1;\n```\n\n> quoted\n\n---",
    );
    expect(tree.map((b) => b.t)).toEqual(["h", "p", "list", "code", "quote", "hr"]);
    const list = tree[2];
    expect(list.t === "list" && list.ordered && list.items.length).toBe(2);
    expect(list.t === "list" && list.items[1].map((b) => b.t)).toEqual(["p", "list"]);
    expect(tree[3]).toEqual({ t: "code", v: "let a = 1;", lang: "js" });
  });

  it("keeps a list directly after a paragraph and a code block that is still streaming", () => {
    expect(parseBlocks("Options:\n- a\n- b").map((b) => b.t)).toEqual(["p", "list"]);
    expect(parseBlocks("```\nhalf written")).toEqual([{ t: "code", v: "half written", lang: "" }]);
  });

  it("treats markup inside code as text", () => {
    expect(parseBlocks("```\n**not bold**\n# not a heading\n```")).toEqual([
      { t: "code", v: "**not bold**\n# not a heading", lang: "" },
    ]);
  });
});

describe("plain text", () => {
  it("removes the markup and keeps the words", () => {
    expect(plainText("**Done.** I added:\n- `tea`\n- *milk*")).toBe("Done. I added:\ntea\nmilk");
  });
});
