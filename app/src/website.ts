export const changelogPage = (lang: string): string =>
  lang.toLowerCase().startsWith("es")
    ? "https://www.tisty.app/es/novedades/"
    : "https://www.tisty.app/changelog/";

export const downloadPage = (lang: string): string =>
  lang.toLowerCase().startsWith("es")
    ? "https://www.tisty.app/es/#download"
    : "https://www.tisty.app/#download";
