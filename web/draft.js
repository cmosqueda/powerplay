export function createDraft({ title, audience, summary, theme, outline }) {
  const name = title.trim();
  if (!name) throw new Error("Enter a presentation title.");

  const slideTitles = outline.split(/\r?\n/).map((line) => line.trim()).filter(Boolean);
  if (slideTitles.length > 16 || slideTitles.some((line) => line.length > 100)) {
    throw new Error("Use up to 16 outline lines with at most 100 characters each.");
  }

  return {
    schemaVersion: 1,
    title: name,
    theme,
    slides: [
      { layout: "cover", title: name, kicker: audience.trim(), body: summary.trim() },
      ...slideTitles.map((slideTitle) => ({ layout: "statement", title: slideTitle })),
    ],
  };
}
