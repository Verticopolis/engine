// What the docs site and the Rust API reference share: the title and the side
// menu. astro.config.mjs hands both to Starlight, and
// scripts/rustdoc-chrome.mjs draws the same header and menu into the pages
// cargo doc writes, so a page added here shows up in both places. The title
// bar itself is TitleBar.astro from @verticopolis/components; title-bar.mjs
// holds its links (the game, GitHub) and the markup rustdoc's pages get.
import { GAME } from "./title-bar.mjs";

export { GITHUB } from "./title-bar.mjs";

/** The site title: names the release when DOCS_REF is an engine tag. */
export function siteTitle(ref = "") {
  const release = ref.match(/^engine-v(.+)$/)?.[1];
  return release ? `Verticopolis engine ${release}` : "Verticopolis engine";
}

/** The site's address, with no trailing slash. */
export const SITE_ORIGIN = "https://docs.verticopolis.com";

/** The site's description, for search results and the structured data. */
export const DESCRIPTION =
  "Developer docs for the Verticopolis simulation engine: the JavaScript package, the Rust crate, the host API and the conformance suite.";

/**
 * The structured data every page carries: this site, published by the studio
 * and about the game, under the ids the game's own page and the other
 * Verticopolis sites use, so search engines tie them together.
 */
export const STRUCTURED_DATA = {
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "WebSite",
      "@id": `${SITE_ORIGIN}/#site`,
      name: "Verticopolis engine docs",
      url: `${SITE_ORIGIN}/`,
      description: DESCRIPTION,
      inLanguage: "en",
      publisher: { "@id": "https://gumlark.com/#studio" },
      about: { "@id": `${GAME}#game` },
    },
    { "@type": "Organization", "@id": "https://gumlark.com/#studio", name: "Gumlark", url: "https://gumlark.com/" },
    { "@type": "VideoGame", "@id": `${GAME}#game`, name: "Verticopolis", url: GAME },
  ],
};

/** The share picture's address, on the live site even in a preview. */
export const SHARE_CARD = `${SITE_ORIGIN}/share-card.png`;

/**
 * The share picture's tags, for a link posted on a social site or in a chat.
 * It is drawn in the look of the help site's cards (brand/share-card.png).
 */
export const SHARE_HEAD = [
  { tag: "meta", attrs: { property: "og:image", content: SHARE_CARD } },
  { tag: "meta", attrs: { property: "og:image:width", content: "1200" } },
  { tag: "meta", attrs: { property: "og:image:height", content: "630" } },
  {
    tag: "meta",
    attrs: { property: "og:image:alt", content: "Engine docs, from Verticopolis, over an art-deco skyline at dusk." },
  },
  { tag: "meta", attrs: { name: "twitter:image", content: SHARE_CARD } },
];

/** The site's robots.txt: every page is public, and the site map is named. */
export const ROBOTS = `# The Verticopolis engine docs (${SITE_ORIGIN}/). Every page is public.
# A pull request's preview under /pr-preview/ stays crawlable so search
# engines read its noindex and leave it out.
User-agent: *
Allow: /

Sitemap: ${SITE_ORIGIN}/sitemap-index.xml
`;

/** The site's name in the title bar on a phone. */
export const SHORT_TITLE = "Engine docs";

/** The path of the Rust API reference's front page. */
export const RUST_REFERENCE = "/rust/verticopolis_engine/";

/** Starlight's sidebar. A `slug` entry takes its label from pages.json. */
export const sidebar = [
  { label: "Overview", link: "/" },
  {
    label: "Guides",
    items: [{ slug: "javascript" }, { slug: "crate" }, { slug: "api" }, { slug: "conformance" }],
  },
  {
    label: "How it works",
    items: [{ slug: "architecture" }, { slug: "engine" }, { slug: "tdt-format" }, { slug: "tdt-byte-map" }],
  },
  {
    label: "Classic canon",
    items: [
      { slug: "parity" },
      { slug: "canon" },
      { slug: "canon-shop-audit" },
      { slug: "canon-parking-audit" },
      { slug: "canon-pc-test-spec" },
      { slug: "canon-pc-run-plan" },
    ],
  },
  {
    label: "Reference",
    items: [{ label: "Rust API reference", link: RUST_REFERENCE }, { slug: "changelog" }],
  },
  { label: "Play Verticopolis", link: GAME },
];
