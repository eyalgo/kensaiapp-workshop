import { afterEach, describe, expect, it } from "vitest";
import { addFontStylesheet } from "../../src/font-stylesheet";

afterEach(() => {
  document.head.querySelectorAll("link").forEach((link) => link.remove());
});

function fontLinks(): HTMLLinkElement[] {
  return [...document.head.querySelectorAll<HTMLLinkElement>('link[rel="stylesheet"]')];
}

describe("the font stylesheet", () => {
  it("the_stylesheet_link_is_added_from_script_with_the_font_services_address", () => {
    expect(fontLinks()).toHaveLength(0);

    addFontStylesheet(document);

    const [link] = fontLinks();
    expect(fontLinks()).toHaveLength(1);
    expect(new URL(link?.href ?? "").origin).toBe("https://fonts.googleapis.com");
    expect(link?.href).toContain("Space+Grotesk");
    expect(link?.href).toContain("Inter");
    expect(link?.href).toContain("display=swap");
  });

  it("adding_it_blocks_no_draw_and_a_failed_load_changes_nothing", () => {
    addFontStylesheet(document);
    const [link] = fontLinks();
    const before = document.body.innerHTML;

    expect(() => link?.dispatchEvent(new Event("error"))).not.toThrow();

    expect(fontLinks()).toEqual([link]);
    expect(document.body.innerHTML).toBe(before);
    // A stylesheet link added from script holds nothing back: it is not parser-blocking, and it is
    // not a `preload` or a script.
    expect(link?.rel).toBe("stylesheet");
    expect(link?.blocking.contains("render")).toBe(false);
  });

  it("it_is_added_once_however_many_times_it_is_called", () => {
    addFontStylesheet(document);
    addFontStylesheet(document);
    addFontStylesheet(document);

    expect(fontLinks()).toHaveLength(1);
  });

  it("it_names_no_other_host", () => {
    addFontStylesheet(document);

    const hosts = fontLinks().map((link) => new URL(link.href).host);
    expect(hosts).toEqual(["fonts.googleapis.com"]);
    // The font files themselves come from fonts.gstatic.com, which the service's own stylesheet names.
    expect(document.head.innerHTML).not.toMatch(/gstatic|cdn|http:\/\//);
  });
});
