// Names the main address of every page of the Rust API reference. cargo doc
// writes no canonical link, and it links a module as `view/index.html` while
// the site's menu links `view/`, so a search engine sees two addresses for one
// page and picks one itself. This script puts the link Starlight already
// writes on the site's own pages into the pages under /rust/, always with the
// folder address. A page that only sends the reader on (a redirect) keeps
// none, because the page it points at has its own.
//
// Usage: node scripts/rustdoc-canonical.mjs <dist folder> [base, like /pr-preview/pr-12/]
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { SITE_ORIGIN } from "../site.mjs";

/** The address a built page is known by: its folder for an index page. */
export function pageAddress(file, base = "/") {
  return `${SITE_ORIGIN}${base}${encodeURI(file.replace(/(^|\/)index\.html$/, "$1"))}`;
}

/** One page with its canonical link; a redirect or a page that has one comes back unchanged. */
export function addCanonical(html, address) {
  const head = html.match(/<head(\s[^>]*)?>([\s\S]*?)<\/head>/i)?.[2];
  if (head === undefined || /http-equiv="?refresh/i.test(head) || /rel="?canonical/i.test(head)) return html;
  return html.replace(/<\/head>/i, () => `<link rel="canonical" href="${address}"></head>`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [dist, base = "/"] = process.argv.slice(2);
  if (!dist) throw new Error("usage: node scripts/rustdoc-canonical.mjs <dist folder> [base]");
  let named = 0;
  for (const entry of readdirSync(join(dist, "rust"), { withFileTypes: true, recursive: true })) {
    if (!entry.isFile() || !entry.name.endsWith(".html")) continue;
    const file = join(entry.parentPath, entry.name);
    const html = readFileSync(file, "utf8");
    const page = addCanonical(html, pageAddress(relative(dist, file).split(sep).join("/"), base));
    if (page === html) continue;
    writeFileSync(file, page);
    named += 1;
  }
  if (named === 0) throw new Error(`no page under ${join(dist, "rust")} took a canonical link`);
  console.log(`named the main address of ${named} Rust reference pages`);
}
