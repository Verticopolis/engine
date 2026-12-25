import { describe, expect, it } from "vitest";
import { addCanonical, pageAddress } from "../docs/engine-site/scripts/rustdoc-canonical.mjs";

describe("pageAddress", () => {
  it("gives a module's index page its folder address", () => {
    expect(pageAddress("rust/verticopolis_engine/view/index.html")).toBe(
      "https://docs.verticopolis.com/rust/verticopolis_engine/view/",
    );
  });

  it("keeps the file name of any other page", () => {
    expect(pageAddress("rust/verticopolis_engine/sim/struct.Simulation.html")).toBe(
      "https://docs.verticopolis.com/rust/verticopolis_engine/sim/struct.Simulation.html",
    );
  });

  it("puts a pull request's preview under its own folder", () => {
    expect(pageAddress("rust/verticopolis_engine/index.html", "/pr-preview/pr-12/")).toBe(
      "https://docs.verticopolis.com/pr-preview/pr-12/rust/verticopolis_engine/",
    );
  });
});

describe("addCanonical", () => {
  const address = "https://docs.verticopolis.com/rust/verticopolis_engine/";

  it("adds the link once, at the end of the page's head", () => {
    const page = addCanonical("<html><head><title>a</title></head><body></body></html>", address);
    expect(page).toBe(
      `<html><head><title>a</title><link rel="canonical" href="${address}"></head><body></body></html>`,
    );
    expect(addCanonical(page, address)).toBe(page);
  });

  it("leaves a redirect alone", () => {
    const redirect = '<head>\n<meta http-equiv="refresh" content="0;URL=../view/index.html">\n</head>';
    expect(addCanonical(redirect, address)).toBe(redirect);
  });

  it("still names a page whose text shows a canonical link or a refresh as code", () => {
    const body = '<body><code>rel="canonical" http-equiv="refresh"</code></body>';
    expect(addCanonical(`<head></head>${body}`, address)).toBe(
      `<head><link rel="canonical" href="${address}"></head>${body}`,
    );
  });
});
